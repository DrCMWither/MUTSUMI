use crate::{
    dataset::{load_feature_dataset, FeatureDataset},
    distance::{abs_diff_unit, js_divergence, ks_distance},
    histogram::normalized_histogram,
    score::{one_minus_weighted_distance, ScoreBreakdown},
};
use anyhow::{Context, Result};
use mutsumi_profile::Profile;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationReport {
    pub profile: String,
    pub target_flows: usize,
    pub candidate_flows: usize,
    pub threshold: f64,
    pub verdict: String,
    pub score: ScoreBreakdown,
}

pub fn evaluate_files(
    profile: &Profile,
    target_path: impl AsRef<Path>,
    candidate_path: impl AsRef<Path>,
) -> Result<EvaluationReport> {
    let target = load_feature_dataset(target_path)?;
    let candidate = load_feature_dataset(candidate_path)?;
    evaluate_dataset(profile, &target, &candidate)
}

pub fn evaluate_dataset(
    profile: &Profile,
    target: &FeatureDataset,
    candidate: &FeatureDataset,
) -> Result<EvaluationReport> {
    let target_sizes = collect_packet_sizes(target);
    let candidate_sizes = collect_packet_sizes(candidate);

    let target_iat = collect_iat(target);
    let candidate_iat = collect_iat(candidate);

    let target_bursts = collect_bursts(target);
    let candidate_bursts = collect_bursts(candidate);

    let target_durations = collect_durations(target);
    let candidate_durations = collect_durations(candidate);

    let packet_bins = &profile.features.packet_size.bins;
    let iat_bins = &profile.features.iat_ms.bins;

    let packet_size_jsd = js_divergence(
        &normalized_histogram(&target_sizes, packet_bins),
        &normalized_histogram(&candidate_sizes, packet_bins),
    );

    let iat_jsd = js_divergence(
        &normalized_histogram(&target_iat, iat_bins),
        &normalized_histogram(&candidate_iat, iat_bins),
    );

    let burst_bins = vec![0.0, 2.0, 3.0, 5.0, 8.0, 13.0, 21.0, 34.0, 55.0];
    let burst_size_jsd = js_divergence(
        &normalized_histogram(&target_bursts, &burst_bins),
        &normalized_histogram(&candidate_bursts, &burst_bins),
    );

    let direction_ratio_abs = abs_diff_unit(
        down_packet_ratio(target),
        down_packet_ratio(candidate),
    );

    let duration_ks = ks_distance(target_durations, candidate_durations);

    let first_n_shape = first_n_shape_distance(target, candidate, profile.extract.keep_first_n_packets);

    let weights = &profile.eval.weights;

    let (score, weighted_distance) = one_minus_weighted_distance(&[
        (weights.packet_size_jsd, packet_size_jsd),
        (weights.iat_jsd, iat_jsd),
        (weights.burst_size_jsd, burst_size_jsd),
        (weights.direction_ratio_abs, direction_ratio_abs),
        (weights.duration_ks, duration_ks),
        (weights.first_n_shape, first_n_shape),
    ]);

    let verdict = if score >= profile.eval.score.accept_threshold {
        "accept"
    } else {
        "reject"
    }
    .to_string();

    Ok(EvaluationReport {
        profile: profile.name.clone(),
        target_flows: target.flows.len(),
        candidate_flows: candidate.flows.len(),
        threshold: profile.eval.score.accept_threshold,
        verdict,
        score: ScoreBreakdown {
            packet_size_jsd,
            iat_jsd,
            burst_size_jsd,
            direction_ratio_abs,
            duration_ks,
            first_n_shape,
            weighted_distance,
            score,
        },
    })
}

pub fn write_json_report(report: &EvaluationReport, path: impl AsRef<Path>) -> Result<()> {
    let s = serde_json::to_string_pretty(report)?;
    fs::write(path.as_ref(), s)
        .with_context(|| format!("failed to write JSON report: {}", path.as_ref().display()))
}

pub fn write_markdown_report(report: &EvaluationReport, path: impl AsRef<Path>) -> Result<()> {
    let s = render_markdown_report(report);
    fs::write(path.as_ref(), s)
        .with_context(|| format!("failed to write Markdown report: {}", path.as_ref().display()))
}

fn render_markdown_report(report: &EvaluationReport) -> String {
    format!(
        "\
# MUTSUMI Evaluation Report

profile: `{}`

target_flows: {}
candidate_flows: {}

## Score

| metric | value |
|---|---:|
| packet_size_jsd | {:.6} |
| iat_jsd | {:.6} |
| burst_size_jsd | {:.6} |
| direction_ratio_abs | {:.6} |
| duration_ks | {:.6} |
| first_n_shape | {:.6} |
| weighted_distance | {:.6} |
| score | {:.6} |

threshold: `{:.6}`

verdict: **{}**
",
        report.profile,
        report.target_flows,
        report.candidate_flows,
        report.score.packet_size_jsd,
        report.score.iat_jsd,
        report.score.burst_size_jsd,
        report.score.direction_ratio_abs,
        report.score.duration_ks,
        report.score.first_n_shape,
        report.score.weighted_distance,
        report.score.score,
        report.threshold,
        report.verdict,
    )
}

fn collect_packet_sizes(dataset: &FeatureDataset) -> Vec<f64> {
    dataset
        .flows
        .iter()
        .flat_map(|f| f.packet_sizes.iter().map(|&x| x as f64))
        .collect()
}

fn collect_iat(dataset: &FeatureDataset) -> Vec<f64> {
    dataset
        .flows
        .iter()
        .flat_map(|f| f.iat_ms.iter().copied())
        .collect()
}

fn collect_bursts(dataset: &FeatureDataset) -> Vec<f64> {
    dataset
        .flows
        .iter()
        .flat_map(|f| f.burst_sizes.iter().map(|&x| x as f64))
        .collect()
}

fn collect_durations(dataset: &FeatureDataset) -> Vec<f64> {
    dataset.flows.iter().map(|f| f.duration_ms).collect()
}

fn down_packet_ratio(dataset: &FeatureDataset) -> f64 {
    let down: u64 = dataset.flows.iter().map(|f| f.down_packets).sum();
    let total: u64 = dataset
        .flows
        .iter()
        .map(|f| f.up_packets + f.down_packets)
        .sum();

    if total == 0 {
        0.0
    } else {
        down as f64 / total as f64
    }
}

fn first_n_shape_distance(target: &FeatureDataset, candidate: &FeatureDataset, n: usize) -> f64 {
    let a = mean_first_n_sizes(target, n);
    let b = mean_first_n_sizes(candidate, n);

    let len = a.len().min(b.len());
    if len == 0 {
        return 1.0;
    }

    let mtu = 1500.0;

    let diff = (0..len)
        .map(|i| ((a[i] - b[i]).abs() / mtu).clamp(0.0, 1.0))
        .sum::<f64>()
        / len as f64;

    diff.clamp(0.0, 1.0)
}

fn mean_first_n_sizes(dataset: &FeatureDataset, n: usize) -> Vec<f64> {
    if dataset.flows.is_empty() || n == 0 {
        return Vec::new();
    }

    let mut sums = vec![0.0; n];
    let mut counts = vec![0.0; n];

    for flow in &dataset.flows {
        for (idx, &size) in flow.packet_sizes.iter().take(n).enumerate() {
            sums[idx] += size as f64;
            counts[idx] += 1.0;
        }
    }

    sums.into_iter()
        .zip(counts)
        .filter_map(|(sum, count)| {
            if count > 0.0 {
                Some(sum / count)
            } else {
                None
            }
        })
        .collect()
}