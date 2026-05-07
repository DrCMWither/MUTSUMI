use crate::model::Profile;
use std::fmt::Write;

pub fn explain_profile(profile: &Profile) -> String {
    let mut out = String::new();

    let _ = writeln!(out, "MUTSUMI profile");
    let _ = writeln!(out, "===============");
    let _ = writeln!(out);
    let _ = writeln!(out, "name: {}", profile.name);
    let _ = writeln!(out, "schema_version: {}", profile.schema_version);
    let _ = writeln!(out, "cover_family: {}", profile.cover_family);
    let _ = writeln!(out);

    let _ = writeln!(out, "flow");
    let _ = writeln!(out, "----");
    let _ = writeln!(out, "transport: {}", profile.flow.transport);
    let _ = writeln!(out, "ports: {:?}", profile.flow.ports);
    let _ = writeln!(
        out,
        "direction_policy: {:?}",
        profile.flow.direction_policy
    );
    let _ = writeln!(out, "idle_timeout_ms: {}", profile.flow.idle_timeout_ms);
    let _ = writeln!(out);

    let _ = writeln!(out, "extract");
    let _ = writeln!(out, "-------");
    let _ = writeln!(
        out,
        "max_packets_per_flow: {}",
        profile.extract.max_packets_per_flow
    );
    let _ = writeln!(
        out,
        "keep_first_n_packets: {}",
        profile.extract.keep_first_n_packets
    );
    let _ = writeln!(
        out,
        "keep_raw_samples: {}",
        profile.extract.keep_raw_samples
    );
    let _ = writeln!(out, "quic.enabled: {}", profile.extract.quic.enabled);
    let _ = writeln!(
        out,
        "quic.classify_udp_443_as_quic_like: {}",
        profile.extract.quic.classify_udp_443_as_quic_like
    );
    let _ = writeln!(
        out,
        "quic.parse_long_header_observables: {}",
        profile.extract.quic.parse_long_header_observables
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "features");
    let _ = writeln!(out, "--------");
    let _ = writeln!(
        out,
        "packet_size.bins: {:?}",
        profile.features.packet_size.bins
    );
    let _ = writeln!(out, "iat_ms.bins: {:?}", profile.features.iat_ms.bins);
    let _ = writeln!(
        out,
        "burst.idle_gap_ms: {}",
        profile.features.burst.idle_gap_ms
    );
    let _ = writeln!(
        out,
        "burst.min_packets: {}",
        profile.features.burst.min_packets
    );
    let _ = writeln!(out);

    let weights = &profile.eval.weights;

    let _ = writeln!(out, "eval");
    let _ = writeln!(out, "----");
    let _ = writeln!(out, "score.method: {}", profile.eval.score.method);
    let _ = writeln!(
        out,
        "score.accept_threshold: {}",
        profile.eval.score.accept_threshold
    );
    let _ = writeln!(out, "weights.packet_size_jsd: {}", weights.packet_size_jsd);
    let _ = writeln!(out, "weights.iat_jsd: {}", weights.iat_jsd);
    let _ = writeln!(out, "weights.burst_size_jsd: {}", weights.burst_size_jsd);
    let _ = writeln!(
        out,
        "weights.direction_ratio_abs: {}",
        weights.direction_ratio_abs
    );
    let _ = writeln!(out, "weights.duration_ks: {}", weights.duration_ks);
    let _ = writeln!(out, "weights.first_n_shape: {}", weights.first_n_shape);

    out
}