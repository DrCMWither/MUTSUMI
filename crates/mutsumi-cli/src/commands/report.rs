use anyhow::{bail, Result};
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct ReportCommand {
    pub input: PathBuf,
}

impl ReportCommand {
    pub fn run(self) -> Result<()> {
        bail!(
            "report command is not implemented yet: input={}",
            self.input.display()
        )
    }
}