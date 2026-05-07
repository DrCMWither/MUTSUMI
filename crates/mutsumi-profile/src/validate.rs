use crate::model::Profile;
use anyhow::{bail, Result};
use std::collections::HashSet;

pub fn validate_profile(profile: &Profile) -> Result<()> {
    validate_basic(profile)?;
    validate_flow(profile)?;
    validate_extract(profile)?;
    validate_features(profile)?;
    validate_eval(profile)?;
    Ok(())
}

fn validate_basic(profile: &Profile) -> Result<()> {
    if profile.schema_version != 1 {
        bail!(
            "unsupported profile schema_version: {}, expected 1",
            profile.schema_version
        );
    }

    if profile.name.trim().is_empty() {
        bail!("profile.name must not be empty");
    }

    if profile.cover_family.trim().is_empty() {
        bail!("profile.cover_family must not be empty");
    }

    Ok(())
}

fn validate_flow(profile: &Profile) -> Result<()> {
    let transport = profile.flow.transport.trim().to_ascii_lowercase();

    match transport.as_str() {
        "udp" | "tcp" => {}
        other => bail!("flow.transport must be either \"udp\" or \"tcp\", got {other:?}"),
    }

    if profile.flow.ports.is_empty() {
        bail!("flow.ports must not be empty");
    }

    let mut seen = HashSet::new();

    for port in &profile.flow.ports {
        if *port == 0 {
            bail!("flow.ports must not contain port 0");
        }

        if !seen.insert(*port) {
            bail!("flow.ports contains duplicate port: {port}");
        }
    }

    if profile.flow.idle_timeout_ms == 0 {
        bail!("flow.idle_timeout_ms must be greater than 0");
    }

    Ok(())
}

fn validate_extract(profile: &Profile) -> Result<()> {
    if profile.extract.max_packets_per_flow == 0 {
        bail!("extract.max_packets_per_flow must be greater than 0");
    }

    if profile.extract.keep_first_n_packets == 0 {
        bail!("extract.keep_first_n_packets must be greater than 0");
    }

    if profile.extract.keep_first_n_packets > profile.extract.max_packets_per_flow {
        bail!(
            "extract.keep_first_n_packets ({}) must not exceed extract.max_packets_per_flow ({})",
            profile.extract.keep_first_n_packets,
            profile.extract.max_packets_per_flow
        );
    }

    let transport = profile.flow.transport.trim().to_ascii_lowercase();

    if profile.extract.quic.enabled && transport != "udp" {
        bail!("extract.quic.enabled requires flow.transport = \"udp\"");
    }

    Ok(())
}

fn validate_features(profile: &Profile) -> Result<()> {
    validate_bins("features.packet_size.bins", &profile.features.packet_size.bins)?;
    validate_bins("features.iat_ms.bins", &profile.features.iat_ms.bins)?;

    if profile.features.burst.idle_gap_ms <= 0.0 {
        bail!("features.burst.idle_gap_ms must be greater than 0");
    }

    if !profile.features.burst.idle_gap_ms.is_finite() {
        bail!("features.burst.idle_gap_ms must be finite");
    }

    if profile.features.burst.min_packets == 0 {
        bail!("features.burst.min_packets must be greater than 0");
    }

    Ok(())
}

fn validate_bins(name: &str, bins: &[f64]) -> Result<()> {
    if bins.len() < 2 {
        bail!("{name} must contain at least two boundaries");
    }

    for value in bins {
        if !value.is_finite() {
            bail!("{name} contains non-finite value: {value}");
        }

        if *value < 0.0 {
            bail!("{name} contains negative value: {value}");
        }
    }

    for pair in bins.windows(2) {
        let left = pair[0];
        let right = pair[1];

        if left >= right {
            bail!("{name} must be strictly increasing, but got {left} >= {right}");
        }
    }

    Ok(())
}

fn validate_eval(profile: &Profile) -> Result<()> {
    let weights = &profile.eval.weights;

    let items = [
        ("eval.weights.packet_size_jsd", weights.packet_size_jsd),
        ("eval.weights.iat_jsd", weights.iat_jsd),
        ("eval.weights.burst_size_jsd", weights.burst_size_jsd),
        (
            "eval.weights.direction_ratio_abs",
            weights.direction_ratio_abs,
        ),
        ("eval.weights.duration_ks", weights.duration_ks),
        ("eval.weights.first_n_shape", weights.first_n_shape),
    ];

    let mut sum = 0.0;

    for (name, value) in items {
        if !value.is_finite() {
            bail!("{name} must be finite");
        }

        if value < 0.0 {
            bail!("{name} must not be negative");
        }

        sum += value;
    }

    if sum <= 0.0 {
        bail!("at least one eval weight must be greater than 0");
    }

    if profile.eval.score.method != "one_minus_weighted_distance" {
        bail!(
            "unsupported eval.score.method: {:?}; currently only \"one_minus_weighted_distance\" is supported",
            profile.eval.score.method
        );
    }

    let threshold = profile.eval.score.accept_threshold;

    if !threshold.is_finite() {
        bail!("eval.score.accept_threshold must be finite");
    }

    if !(0.0..=1.0).contains(&threshold) {
        bail!("eval.score.accept_threshold must be in [0, 1]");
    }

    Ok(())
}