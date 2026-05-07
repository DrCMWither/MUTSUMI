use anyhow::{Context, Result};
use mutsumi_common::FlowFeatures;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

#[derive(Debug, Clone)]
pub struct FeatureDataset {
    pub flows: Vec<FlowFeatures>,
}

pub fn load_feature_dataset(path: impl AsRef<Path>) -> Result<FeatureDataset> {
    let path = path.as_ref();
    let file = File::open(path)
        .with_context(|| format!("failed to open feature dataset: {}", path.display()))?;

    let reader = BufReader::new(file);
    let mut flows = Vec::new();

    for (idx, line) in reader.lines().enumerate() {
        let line = line.with_context(|| format!("failed to read line {}", idx + 1))?;

        if line.trim().is_empty() {
            continue;
        }

        let flow: FlowFeatures = serde_json::from_str(&line)
            .with_context(|| format!("failed to parse JSONL line {}", idx + 1))?;

        flows.push(flow);
    }

    Ok(FeatureDataset { flows })
}