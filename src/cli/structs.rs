//! This module defines the data structures for command-line arguments.

use clap::Parser;

/// Arguments for the configuration command.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct ConfigArgs {
    /// GitHub Personal Access Token (PAT)
    /// Example: --token ghp_xxx... (with appropriate scopes)
    #[arg(short, long)]
    pub token: String,

    /// Github Username
    /// Example: --username MaxMustermann
    #[arg(short, long)]
    pub username: String,

    /// Github Email
    /// Example: --email max@mustermann.de
    #[arg(short, long)]
    pub email: String,
}

/// Arguments for the report generation command.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct ReportGenArgs {
    /// Github Repository
    /// Example: --repo Chronos
    #[arg(short, long)]
    pub repo: String,
}
