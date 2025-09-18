//! This module handles the command-line interface (CLI) commands.

use crate::{
    cli::{
        commands::{Cli, Commands},
        structs::{ConfigArgs, ReportGenArgs},
    },
    github_api::collect_github_data,
};
use clap::CommandFactory;
use tokio::sync::{mpsc, oneshot};

/// Reads and executes the given CLI command.
pub async fn read_command(cli: Cli) {
    match &cli.command {
        Some(Commands::Help { name }) => {
            help_command(name);
        }
        Some(Commands::ReportGen(_args)) => {
            report_gen_command(_args).await;
        }
        Some(Commands::Config(_args)) => {
            config_command(_args);
        }
        None => {
            Cli::command().print_help().expect("Failed to print help");
            println!();
        }
    }
}

/// Displays help information for a given command or the main CLI.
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
        }
        None => {
            Cli::command().print_help().expect("Failed to print help");
            println!();
        }
    }
}

/// Generates a report based on GitHub data.
async fn report_gen_command(_args: &ReportGenArgs) {
    let (tx, rx) = oneshot::channel();
    let (event_tx, _) = mpsc::channel(1);
    let (progress_tx, _) = mpsc::channel(1);
    collect_github_data(_args.repo.clone(), rx, event_tx, progress_tx)
        .await
        .unwrap();
}

/// Configures GitHub settings via CLI arguments.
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
