//! What the engine learns from: a match the app recorded or a game from the client's history.
//! Saved histories carry more fields and may lack some; only these are read.

use serde::{Deserialize, Serialize};

use super::ItemIds;
use crate::Field;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearningEnemy {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub champion_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub position: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub items: Field<ItemIds>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LearningEntry {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub champion_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub role: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub opponent_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemies: Field<Vec<Option<LearningEnemy>>>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub items: Field<ItemIds>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub win: Field<bool>,
}
