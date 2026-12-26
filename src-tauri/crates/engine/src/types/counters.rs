//! Counter-picks: the answer, and what the player says of themselves.

use serde::{Deserialize, Serialize};

use super::{Names, Reason};
use crate::JsMap;

/// The player's champion pool, by role.
pub type Pool = JsMap<Option<Names>>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CounterPick {
    pub id: String,
    /// 0 to 100; the usual pick of the lane has 50.
    pub score: f64,
    pub reasons: Vec<Reason>,
}
