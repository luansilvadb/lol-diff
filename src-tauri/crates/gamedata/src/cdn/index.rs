//! index.json: which release is current.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Index {
    /// The database layout (`SCHEMA`).
    pub format: u32,
    /// Grows with every publication, also one that goes back to older files.
    pub release: u32,
    /// The game version of the release.
    pub patch: String,
    /// ISO 8601, UTC.
    pub published_at: String,
}
