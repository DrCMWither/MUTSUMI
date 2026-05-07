use anyhow::Result;
use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct ProfileCommand {
    #[command(subcommand)]
    command: ProfileSubcommand,
}

#[derive(Debug, Subcommand)]
enum ProfileSubcommand {
    Validate { path: PathBuf },
    Explain { path: PathBuf },
}

impl ProfileCommand {
    pub fn run(self) -> Result<()> {
        match self.command {
            ProfileSubcommand::Validate { path } => {
                let profile = mutsumi_profile::load_profile(&path)?;
                mutsumi_profile::validate_profile(&profile)?;
                println!("ok: {}", profile.name);
                Ok(())
            }
            ProfileSubcommand::Explain { path } => {
                let profile = mutsumi_profile::load_profile(&path)?;
                println!("{}", mutsumi_profile::explain_profile(&profile));
                Ok(())
            }
        }
    }
}