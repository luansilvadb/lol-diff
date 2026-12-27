//! Who a build is for and against. Item ids are JSON numbers or null: the League client and the
//! game may send anything, and an entry that names no item still takes an inventory slot.

use serde::{Deserialize, Serialize};

use crate::Field;

pub type Names = Vec<Option<String>>;
pub type ItemIds = Vec<Option<f64>>;

/// Boots in a slot the game does not report (core/live/BootsTracker.ts).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HiddenBoots {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub id: Field<f64>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub finished: Field<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuildRequest {
    pub champion_id: String,
    pub enemy_id: Option<String>,
    // Without one, the champion's most played.
    pub role: Option<String>,
}
