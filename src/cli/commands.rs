use clap::{ Parser };

use crate::cli::structs::*;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>
}

#[derive(clap::Subcommand)]
pub enum Commands {
    Help { name: Option<String> },
    Test,
    ReportGen(ReportGenArgs),
    Config(ConfigArgs)
}
