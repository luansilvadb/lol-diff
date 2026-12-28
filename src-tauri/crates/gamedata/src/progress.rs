//! progress.json: how far the engine's builds are from beating the ones people make, champion by
//! champion, measured over real matches (`coach follow`) and summed up by `coach progress`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A base may lack it: the app then says that nothing was measured yet.
pub const PROGRESS_FILE: &str = "progress.json";

/// What was found of a champion in a lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Passes,
    Ties,
    Loses,
    Measuring,
}

/// `wins` and `margin` describe the items; the optional rune pair describes the runes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ProgressLane {
    pub verdict: Verdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub wins: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub margin: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub runes_wins: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub runes_margin: Option<f64>,
    #[serde(default)]
    pub matches: u32,
    /// The engine recommends something that almost nobody has done: there is nothing to judge it by.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(test, ts(optional, as = "Option<bool>"))]
    pub untried: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ProgressTotal {
    pub wins: f64,
    pub margin: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ProgressTier {
    pub wins: f64,
    pub margin: f64,
    pub matches: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ProgressReading {
    /// The day it was measured, as 2026-12-31.
    pub at: String,
    pub patch: String,
    pub matches: u32,
    /// Absent where too little was asked about to tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub total: Option<ProgressTotal>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, ProgressTier>"))]
    pub tiers: BTreeMap<String, ProgressTier>,
    /// By champion id, then by lane: one of `ROLES` in lower case.
    #[cfg_attr(test, ts(type = "Record<string, Record<string, ProgressLane>>"))]
    pub champions: BTreeMap<String, BTreeMap<String, ProgressLane>>,
}

/// The readings, from the oldest to the newest.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ProgressFile {
    pub readings: Vec<ProgressReading>,
}
