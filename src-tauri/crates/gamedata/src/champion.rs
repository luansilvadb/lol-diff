//! One champion of champions.json.

use serde::{Deserialize, Serialize};

use crate::OrderedMap;

/// One of `ROLES`; a position the source names otherwise is passed through as it came.
pub type Role = String;
pub const ROLES: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageType {
    #[serde(rename = "AD")]
    Ad,
    #[serde(rename = "AP")]
    Ap,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChampionSpell {
    pub key: String,
    pub cooldown: String,
    pub cost: String,
    pub range: String,
    pub maxrank: u32,
    pub icon: String,
    pub labels: Vec<String>,
}

/// Damage ratios in % of AP / AD summed over the abilities at maximum rank, then counts of the
/// abilities (passive included) that work through basic attacks, apply on-hit effects, grant
/// attack speed, mention critical strikes and mention critical strike chance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampionScaling {
    pub ap: f64,
    pub ad: f64,
    pub attack: u32,
    pub on_hit: u32,
    pub attack_speed: u32,
    pub crit: u32,
    pub crit_chance: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Champion {
    pub id: String,
    pub key: u32,
    pub tags: Vec<String>,
    pub resource: String,
    pub info: OrderedMap<f64>,
    pub stats: OrderedMap<f64>,
    pub positions: Vec<Role>,
    /// % of games per position; null when the champion has no play rates.
    pub position_rates: Option<OrderedMap<f64>>,
    pub archetypes: Vec<String>,
    pub attack_type: String,
    pub damage_type: DamageType,
    pub ratings: OrderedMap<f64>,
    pub passive_icon: String,
    pub spells: Vec<ChampionSpell>,
    /// Ability trait counts (hardCC, dash, heal…) plus range figures.
    pub traits: OrderedMap<f64>,
    /// Missing for champions Meraki does not list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scaling: Option<ChampionScaling>,
    pub icon: String,
}
