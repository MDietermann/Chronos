//! This module defines the command-line interface (CLI) commands for the application.

use clap::Parser;

use crate::cli::structs::*;

/// The main CLI struct for Chronos.
///
/// This struct defines the top-level commands and their arguments.
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// The subcommand to execute.
    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// Defines the available subcommands for the Chronos CLI.
#[derive(clap::Subcommand)]
pub enum Commands {
    /// Displays help information for a command.
    Help { name: Option<String> },
    /// Generates a report.
    ReportGen(ReportGenArgs),
    /// Configures application settings.
    Config(ConfigArgs),
}
