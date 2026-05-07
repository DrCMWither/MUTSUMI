use crate::{Direction, FlowId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowFeatures {
    pub schema_version: u32,
    pub trace_id: String,
    pub flow: FlowId,

    pub packet_count: u64,
    pub byte_count: u64,
    pub duration_ms: f64,

    pub up_packets: u64,
    pub down_packets: u64,
    pub up_bytes: u64,
    pub down_bytes: u64,

    pub packet_sizes: Vec<u32>,
    pub directions: Vec<Direction>,
    pub iat_ms: Vec<f64>,
    pub burst_sizes: Vec<u32>,

    pub quic_like: bool,
}