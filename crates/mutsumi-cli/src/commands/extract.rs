use anyhow::{bail, Result};
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct ExtractCommand {
    #[arg(long)]
    pub profile: PathBuf,

    #[arg(long)]
    pub input: PathBuf,

    #[arg(long)]
    pub output: PathBuf,
}

impl ExtractCommand {
    pub fn run(self) -> Result<()> {
        bail!(
            "extract command is not implemented yet: profile={}, input={}, output={}",
            self.profile.display(),
            self.input.display(),
            self.output.display()
        )
    }
}