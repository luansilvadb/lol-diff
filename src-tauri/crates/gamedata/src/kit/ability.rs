//! One ability of a sheet: its costs, its reach and what it does.

use serde::{Deserialize, Serialize};

use super::{Boost, Control, Dash, Hit, State};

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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unresolved {
    pub what: String,
    pub why: String,
}
