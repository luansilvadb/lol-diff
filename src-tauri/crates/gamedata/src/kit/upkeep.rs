//! What an ability that stays on takes while it does.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Upkeep {
    /// Mana or energy a second, per rank.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub per_second: Vec<f64>,
    /// And this share of the whole bar each second.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub share_of_max: f64,
}

fn is_zero(share: &f64) -> bool {
    *share == 0.0
}
