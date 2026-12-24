//! The one error type of the builder.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A source file could not be fetched: the database would be incomplete.
    #[error("could not get {url}: {reason}")]
    Source { url: String, reason: String },
    /// A source file was fetched but does not hold what the builder reads.
    #[error("unexpected data in {url}: {reason}")]
    Shape { url: String, reason: String },
    #[error("unexpected data: {0}")]
    Data(String),
    #[error("{}: {source}", path.display())]
    Io { path: PathBuf, source: std::io::Error },
    /// A relative path that would leave its folder.
    #[error("path not allowed: {0}")]
    Path(String),
    #[error("{0}")]
    Usage(String),
    #[error("{0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Client(#[from] reqwest::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
