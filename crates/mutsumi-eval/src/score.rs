use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreBreakdown {
    pub packet_size_jsd: f64,
    pub iat_jsd: f64,
    pub burst_size_jsd: f64,
    pub direction_ratio_abs: f64,
    pub duration_ks: f64,
    pub first_n_shape: f64,
    pub weighted_distance: f64,
    pub score: f64,
}

pub fn one_minus_weighted_distance(items: &[(f64, f64)]) -> (f64, f64) {
    let weight_sum: f64 = items.iter().map(|(w, _)| *w).sum();

    if weight_sum <= 0.0 {
        return (1.0, 0.0);
    }

    let d = items
        .iter()
        .map(|(w, value)| w * value.clamp(0.0, 1.0))
        .sum::<f64>()
        / weight_sum;

    let score = 1.0 - d.clamp(0.0, 1.0);
    (score, d)
}