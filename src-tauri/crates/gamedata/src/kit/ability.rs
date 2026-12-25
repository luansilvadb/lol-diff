//! One ability of a sheet: its costs, its reach and what it does.

use serde::{Deserialize, Serialize};

use super::{Boost, Control, Dash, Hit, State, Trigger};
use crate::gear::{Refund, Shred};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slot {
    P,
    Q,
    W,
    E,
    R,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ability {
    pub slot: Slot,
    /// The game's record, which mechanics and reports name.
    pub spell: String,
    /// The name of a second form's ability (a spider, a cannon); None for the default one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    pub ranks: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cooldown: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cost: Vec<f64>,
    pub resource: Resource,
    pub cast_time: f64,
    /// None when the ability has no reach of its own or covers the whole map.
    pub range: Option<f64>,
    pub missile_speed: Option<f64>,
    pub target: Target,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charges: Option<Charges>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hits: Vec<Hit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<Control>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash: Option<Dash>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boosts: Vec<Boost>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<State>,
    /// Where the charges held grow with the rank; `charges.max` is the most of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charges_by_rank: Vec<u8>,
    /// The same unit cannot be affected again for this long, per rank.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_cooldown: Vec<f64>,
    /// Set when bonus attack speed also shortens the cooldown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooldown_by_attack_speed: Option<CooldownByAttackSpeed>,
    /// The next attacks the ability changes: what waits for an attack lasts that many of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empowered: Option<Empowered>,
    /// Armor and magic resist the target loses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shreds: Vec<Shred>,
    /// Cooldown given back, and what does it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refunds: Vec<CooldownRefund>,
    /// What could not be worked out. Nothing is left as a silent zero.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<Unresolved>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resource {
    #[default]
    None,
    Mana,
    Energy,
    Health,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    #[default]
    Single,
    Area,
    Line,
    Cone,
    SelfCast,
    Ally,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Empowered {
    pub attacks: u8,
    /// How long the champion has to use them; None where the game says nothing.
    pub seconds: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CooldownRefund {
    pub on: Trigger,
    /// `what` is `Itself` for the ability's own cooldown; `share` is of the time left.
    pub refund: Refund,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unresolved {
    pub what: String,
    pub why: String,
}
