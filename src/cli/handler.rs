use std::collections::HashMap;
use clap::CommandFactory;
use crate::{
    cli::{commands::{
        Cli, Commands
    }, structs::{ConfigArgs, ReportGenArgs}},
    create_log,
    github_api::{
        collect_github_data,
        structs::CommitResponse
    }
};


pub async fn read_command(cli: Cli) {
    match &cli.command {
        Some(Commands::Help { name }) => {
            help_command(name);
        },
        Some(Commands::ReportGen(_args)) => {
            report_gen_command(_args).await;
        },
        Some(Commands::Config(_args)) => {
            config_command(_args);
        },
        None => {
            Cli::command().print_help().expect("Failed to print help");
            println!();
        },
    }
}

fn help_command(name: &Option<String>) {
     match name {
                Some(cmd_name) => {
                    let mut cmd = Cli::command();
                    if let Some(subcmd) = cmd.find_subcommand_mut(cmd_name) {
                        subcmd.print_help().expect("Failed to print help");
                        println!();
                    } else {
                        println!("Command '{}' not found.", cmd_name);
                    }
                },
                None => {
                    Cli::command().print_help().expect("Failed to print help");
                    println!();
                }
            }
}

async fn report_gen_command(_args: &ReportGenArgs) {
    let commits_map: HashMap<String, Vec<CommitResponse>> = collect_github_data(_args.repo.clone()).expect("GitHub data could not be collected!");
    let json_content = serde_json::to_string_pretty(&commits_map).expect("Failed to serialize commits map to JSON");
    let _ = create_log(json_content, _args.repo.clone()).await;
}

fn config_command(_args: &ConfigArgs) {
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
