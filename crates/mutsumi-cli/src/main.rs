mod commands;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "MUTSUMI")]
#[command(about = "mobile")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Profile(commands::profile::ProfileCommand),
    Extract(commands::extract::ExtractCommand),
    Eval(commands::eval::EvalCommand),
    Report(commands::report::ReportCommand),
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Command::Profile(cmd) => cmd.run(),
        Command::Extract(cmd) => cmd.run(),
        Command::Eval(cmd) => cmd.run(),
        Command::Report(cmd) => cmd.run(),
    }
}