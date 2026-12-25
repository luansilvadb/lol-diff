//! The one error type of the commands. It crosses the IPC boundary as its message, so the
//! frontend gets a readable string (shown in toasts like "Export failed: …").

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Http(#[from] reqwest::Error),
    #[error("{0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Tauri(#[from] tauri::Error),
    #[error("{0}")]
    Update(#[from] velopack::Error),
    /// A path outside the app's data folders, or not a plain relative path.
    #[error("path not allowed: {0}")]
    Path(String),
    /// The League client is not running or refused the request.
    #[error("{0}")]
    Lcu(String),
    #[error("{0}")]
    Other(String),
    /// There is no database to recommend anything from.
    #[error("no database: {0}")]
    NoDatabase(&'static str),
    /// A request named saved matches that were replaced (platform/engine.ts reads this message).
    #[error("history out of date")]
    StaleHistory,
    /// A newer question of the same screen took its place (platform/engine.ts reads this message).
    #[error("superseded by a newer question")]
    Superseded,
    /// What was working on the answer ended without one.
    #[error("no answer: {0}")]
    NoAnswer(String),
    #[error("{0}")]
    Engine(#[from] ::engine::EngineError),
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
