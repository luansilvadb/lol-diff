//! The player's saved matches. The app uploads them once per change and keeps them; the requests
//! that learn from them name the upload by its version, because carrying a thousand matches with
//! each one costs tens of milliseconds.

use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::LearningEntry;

pub type History = Vec<Option<LearningEntry>>;

/// An upload of the saved matches.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct HistoryRequest {
    #[serde(deserialize_with = "lenient_history")]
    #[cfg_attr(test, ts(type = "LearningEntry[]"))]
    pub entries: History,
}

/// A record the engine cannot read is left out, so one broken line of a saved history does not
/// take every recommendation with it.
fn lenient_history<'de, D: Deserializer<'de>>(deserializer: D) -> Result<History, D::Error> {
    let records = Option::<Vec<Value>>::deserialize(deserializer)?.unwrap_or_default();
    Ok(records.into_iter().filter_map(|record| serde_json::from_value(record).ok()).collect())
}
