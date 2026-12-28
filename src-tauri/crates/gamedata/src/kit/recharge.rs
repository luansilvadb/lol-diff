//! When an ability is there to be used again.

use serde::{Deserialize, Serialize};

use super::Trigger;
use crate::gear::Refund;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charges {
    pub max: u8,
    pub recharge: Vec<f64>,
}

/// The cooldown loses `per_bonus` of itself for each 100% of bonus attack speed, `at_most` at most.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CooldownByAttackSpeed {
    pub per_bonus: f64,
    pub at_most: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CooldownRefund {
    pub on: Trigger,
    /// `what` is `Itself` for the ability's own cooldown; `share` is of the time left.
    pub refund: Refund,
}
