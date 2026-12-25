//! Counter-picks: the request and its answer.

use serde::{Deserialize, Serialize};

use super::{LearningEntry, Names, Reason};
use crate::{Field, JsMap};

/// The player's own counter lists, by enemy champion id; they replace the curated ones.
pub type Overrides = JsMap<Option<Names>>;
/// The player's champion pool, by role.
pub type Pool = JsMap<Option<Names>>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CounterPick {
    pub id: String,
    pub score: f64,
    pub reasons: Vec<Reason>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterRequest {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub role: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemy_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub ally_ids: Field<Names>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemy_ids: Field<Names>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub exclude_ids: Field<Names>,
    // Champion keys the client lets the player pick (empty or missing: any).
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub pickable_ids: Field<Vec<Option<f64>>>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub pool: Field<Pool>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub mastery: Field<JsMap<Option<f64>>>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub overrides: Field<Overrides>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub history: Field<Vec<Option<LearningEntry>>>,
    // 15 when absent.
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub limit: Field<f64>,
}
