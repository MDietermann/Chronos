use clap::Parser;

/// Chronos - A CLI tool to interact with the GitHub API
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

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct ReportGenArgs {
    /// Github Repository
    /// Example: --repo Chronos
    #[arg(short, long)]
    pub repo: String,
}
