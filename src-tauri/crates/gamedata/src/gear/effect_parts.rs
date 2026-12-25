//! The figures each kind of effect carries.

use serde::{Deserialize, Serialize};

use super::{Effect, GearStat};
use crate::kit::{Formula, Scope};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grant {
    pub stat: GearStat,
    pub amount: Formula,
    pub seconds: Option<f64>,
    /// Where the amount may not pass another figure, as one that grows with the level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<Formula>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Convert {
    pub to: GearStat,
    /// The source stat is a factor of the formula.
    pub amount: Formula,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Multiply {
    pub stat: GearStat,
    pub scope: Scope,
    pub share: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageFilter {
    #[default]
    All,
    Physical,
    Magic,
    MagicAndTrue,
    Attacks,
    Abilities,
    Ultimate,
    Crits,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Amplify {
    /// The share more at its best (0.08 is 8%).
    pub amount: Formula,
    pub of: DamageFilter,
    pub seconds: Option<f64>,
    /// Where it grows with something; None for a constant.
    pub ramp: Option<Ramp>,
    /// The share for damage that hits an area, where the game gives it less than the rest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<Formula>,
}

/// From `least` at `from` of `by`, straight up to the full amount at `to`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ramp {
    pub by: RampBy,
    pub from: f64,
    pub to: f64,
    pub least: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RampBy {
    /// Shares of the maximum health.
    OwnerHealth,
    TargetHealth,
    /// Points of bonus health the target has.
    TargetBonusHealth,
    /// The target's maximum health minus the owner's.
    HealthDifference,
    Distance,
    CombatSeconds,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mitigate {
    pub of: DamageFilter,
    pub amount: Formula,
    /// A flat amount off each instance rather than a share.
    pub flat: bool,
    pub seconds: Option<f64>,
    /// How many instances it covers.
    pub hits: Option<u8>,
    /// The most a flat amount may take off one instance, as a share of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_most: Option<f64>,
    /// The share of the amount that applies to damage over time, where it is less than all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over_time: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shred {
    pub armor: Option<Formula>,
    pub magic_resist: Option<Formula>,
    /// Shares of the total rather than points.
    pub percent: bool,
    pub seconds: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stacking {
    pub max: u16,
    /// Seconds after the last one before they fall; None for the whole fight.
    pub seconds: Option<f64>,
    /// Stacks each trigger adds.
    pub per_trigger: u8,
    pub per_stack: Vec<Effect>,
    /// On top, while full.
    pub at_max: Vec<Effect>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refunded {
    BasicAbilities,
    Ultimate,
    Abilities,
    /// The piece's own cooldown.
    Itself,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Refund {
    pub what: Refunded,
    pub seconds: Option<Formula>,
    /// Share of the remaining cooldown.
    pub share: Option<Formula>,
}
