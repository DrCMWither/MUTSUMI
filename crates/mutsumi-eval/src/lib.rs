mod dataset;
mod distance;
mod histogram;
mod report;
mod score;

pub use dataset::{load_feature_dataset, FeatureDataset};
pub use report::{EvaluationReport, evaluate_files, write_json_report, write_markdown_report};