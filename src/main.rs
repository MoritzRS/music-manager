mod commands;
mod schema;
mod yt_dlp;

use anyhow::Result;
use clap::Parser;

use crate::commands::{Commands, add, bundle, init, sync};

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Command to run
    #[command(subcommand)]
    command: Commands,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => init::run(),
        Commands::Add(args) => add::run(&args).await,
        Commands::Sync(args) => sync::run(&args).await,
        Commands::Bundle(args) => bundle::run(&args),
    }
}
