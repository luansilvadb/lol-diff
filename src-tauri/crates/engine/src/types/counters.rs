//! Counter-picks: the answer, and what the player says of themselves.

use serde::{Deserialize, Serialize};

use super::{Names, Reason};
use crate::JsMap;

/// The player's champion pool, by role.
pub type Pool = JsMap<Option<Names>>;

/// What stands behind a number counted from real matches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Evidence {
    pub matches: u32,
    /// The truth is within this much of the number, 19 times in 20.
    pub margin: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CounterPick {
    pub id: String,
    /// Matches in 100 it wins more than the usual pick of the lane, below zero for fewer.
    pub score: f64,
    /// Of the champion in this lane. None with too few matches: it counts as the usual pick.
    pub measured: Option<Evidence>,
    pub reasons: Vec<Reason>,
}
