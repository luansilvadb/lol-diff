//! index.json: which release is current.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Index {
    /// The database layout (`SCHEMA`).
    pub format: u32,
    /// Grows with every publication, also one that goes back to older files.
    pub release: u32,
    /// The Data Dragon version of the release.
    pub patch: String,
    /// ISO 8601, UTC.
    pub published_at: String,
    /// When the robot last ran, updated about once a day: an old one means it stopped.
    pub checked_at: String,
    /// Set while newer data exists that was not published.
    pub held: Option<Held>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Held {
    pub patch: String,
    /// ISO 8601, UTC.
    pub since: String,
    pub reasons: Vec<HeldReason>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeldReason {
    /// One of `cdn::codes`; a reader must accept one it does not know.
    pub code: String,
    /// Short, in English.
    pub detail: String,
}
