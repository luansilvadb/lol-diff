//! What a build is asked for. Item ids are JSON numbers or null: the League client and the
//! game may send anything, and an entry that names no item still takes an inventory slot.

use serde::{Deserialize, Serialize};

use super::LearningEntry;
use crate::{Field, JsMap};

pub type Names = Vec<Option<String>>;
pub type ItemIds = Vec<Option<f64>>;
/// Items by champion id.
pub type EnemyItems = JsMap<Option<ItemIds>>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EnemyScore {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub kills: Field<f64>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub deaths: Field<f64>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub assists: Field<f64>,
}

/// Boots in a slot the game does not report (core/live/BootsTracker.ts).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HiddenBoots {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub id: Field<f64>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub finished: Field<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildRequest {
    pub champion_id: String,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemy_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemy_ids: Field<Names>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub role: Field<String>,
    // In a match: what each enemy bought and their score, by champion id.
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemy_items: Field<EnemyItems>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemy_stats: Field<JsMap<Option<EnemyScore>>>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemy_levels: Field<JsMap<Option<f64>>>,
    // What each ally (the player excluded) bought, by champion id.
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub ally_items: Field<EnemyItems>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub owned_items: Field<ItemIds>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub hidden_boots: Field<HiddenBoots>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub gold: Field<f64>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub history: Field<Vec<Option<LearningEntry>>>,
}
