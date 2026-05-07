use anyhow::Result;
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct EvalCommand {
    #[arg(long)]
    pub profile: PathBuf,

    #[arg(long)]
    pub target: PathBuf,

    #[arg(long)]
    pub candidate: PathBuf,

    #[arg(long)]
    pub report: PathBuf,

    #[arg(long)]
    pub json: Option<PathBuf>,
}

impl EvalCommand {
    pub fn run(self) -> Result<()> {
        let profile = mutsumi_profile::load_profile(&self.profile)?;
        mutsumi_profile::validate_profile(&profile)?;

        let eval_report =
            mutsumi_eval::evaluate_files(&profile, &self.target, &self.candidate)?;

        mutsumi_eval::write_markdown_report(&eval_report, &self.report)?;

        if let Some(json_path) = self.json {
            mutsumi_eval::write_json_report(&eval_report, json_path)?;
        }

        println!(
            "score={:.6}, threshold={:.6}, verdict={}",
            eval_report.score.score,
            eval_report.threshold,
            eval_report.verdict
        );

        Ok(())
    }
}