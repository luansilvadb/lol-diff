//! What an ability takes from the health of whoever casts it.

use serde::{Deserialize, Serialize};

use super::{Formula, Slot};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HealthCost {
    pub amount: Formula,
    /// Paid again every second the ability lasts, not once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub per_second: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spared: Option<Spared>,
}

/// A `share` of the cost is not paid during the `seconds` after the key `after` lands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spared {
    pub share: Formula,
    pub after: Slot,
    pub seconds: f64,
}
