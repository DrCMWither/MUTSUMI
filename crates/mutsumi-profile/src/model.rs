use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub schema_version: u32,
    pub name: String,
    pub cover_family: String,
    pub flow: FlowSection,
    pub extract: ExtractSection,
    pub features: FeatureSection,
    pub eval: EvalSection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowSection {
    pub transport: String,
    pub ports: Vec<u16>,
    pub direction_policy: DirectionPolicy,
    pub idle_timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirectionPolicy {
    FirstObservedEndpointIsClient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractSection {
    pub max_packets_per_flow: usize,
    pub keep_first_n_packets: usize,
    pub keep_raw_samples: bool,
    pub quic: QuicExtractSection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuicExtractSection {
    pub enabled: bool,
    pub classify_udp_443_as_quic_like: bool,
    pub parse_long_header_observables: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureSection {
    pub packet_size: HistogramFeature,
    pub iat_ms: HistogramFeature,
    pub burst: BurstFeature,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistogramFeature {
    pub bins: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BurstFeature {
    pub idle_gap_ms: f64,
    pub min_packets: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalSection {
    pub weights: EvalWeights,
    pub score: ScoreSection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalWeights {
    pub packet_size_jsd: f64,
    pub iat_jsd: f64,
    pub burst_size_jsd: f64,
    pub direction_ratio_abs: f64,
    pub duration_ks: f64,
    pub first_n_shape: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreSection {
    pub method: String,
    pub accept_threshold: f64,
}