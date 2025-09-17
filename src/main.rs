mod cli;
mod components;
mod github_api;
mod ollama;

use clap::CommandFactory;
use clap::Parser;
use dotenv::dotenv;
use std::collections::HashMap;
use std::io::Write;

use crate::cli::commands::{Cli, Commands};
use crate::cli::helper;
use crate::github_api::collect_github_data;
use crate::github_api::structs::CommitResponse;
use crate::ollama::generate_text;

#[tokio::main]
async fn main() {
    dotenv().ok();
    helper::cli_header("CHRONOS REPORT GENERATION".to_string());

    let cli = Cli::parse();
    match &cli.command {
        Some(Commands::Help { name }) => match name {
            Some(cmd_name) => {
                let mut cmd = Cli::command();
                if let Some(subcmd) = cmd.find_subcommand_mut(cmd_name) {
                    subcmd.print_help().expect("Failed to print help");
                    println!();
                } else {
                    println!("Command '{}' not found.", cmd_name);
                }
            }
            None => {
                Cli::command().print_help().expect("Failed to print help");
                println!();
            }
        },
        Some(Commands::Test) => {
            println!("Test command executed.");
        }
        Some(Commands::ReportGen(_args)) => {
            let commits_map: HashMap<String, Vec<CommitResponse>> =
                collect_github_data(_args.repo.clone())
                    .expect("GitHub data could not be collected!");
            let json_content = serde_json::to_string_pretty(&commits_map)
                .expect("Failed to serialize commits map to JSON");
            let _ = create_log(json_content, _args.repo.clone()).await;
        }
        Some(Commands::Config(_args)) => {
            if !_args.email.is_empty() {
                let email = _args.email.clone();
                unsafe { std::env::set_var("GITHUB_EMAIL", email.clone()) };
                println!("GITHUB_EMAIL set to {}", email);
            }
            if !_args.username.is_empty() {
                let username = _args.username.clone();
                unsafe { std::env::set_var("GITHUB_USERNAME", username.clone()) };
                println!("GITHUB_USERNAME set to {}", username);
            };
            if !_args.token.is_empty() {
                let token = _args.token.clone();
                unsafe { std::env::set_var("GITHUB_PAT", token) };
                println!("GITHUB_PAT set!");
            };
        }
        None => {
            Cli::command().print_help().expect("Failed to print help");
            println!();
        }
    }
}

async fn create_log(content: String, repo: String) -> std::io::Result<()> {
    let ollama_response = generate_text(&content).await;
    match ollama_response {
        Ok(response) => {
            let log_file_name = format!("{}_log.md", repo);
            let mut log_file = std::fs::File::create(log_file_name.clone())?;
            log_file.write_all(response.as_bytes())?;
            println!("Log file '{}' created successfully.", log_file_name);
            Ok(())
        }
        Err(e) => {
            println!("Error generating text with Ollama: {:#?}", e);
            Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Ollama text generation failed",
            ))
        }
    }
}
