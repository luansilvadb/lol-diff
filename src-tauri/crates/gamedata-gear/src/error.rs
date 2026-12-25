//! What can stop the sheets from being made at all.

#[derive(Debug, thiserror::Error)]
pub enum GearError {
    #[error("cannot read {path}: {source}")]
    Read { path: String, source: std::io::Error },
    #[error("{path} is not JSON: {source}")]
    Json { path: String, source: serde_json::Error },
    #[error("{0}")]
    Missing(String),
}
