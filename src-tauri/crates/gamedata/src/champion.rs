//! One champion of champions.json.

use serde::{Deserialize, Serialize};

use crate::OrderedMap;

/// One of `ROLES`; a position the source names otherwise is passed through as it came.
pub type Role = String;
pub const ROLES: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum DamageType {
    #[serde(rename = "AD")]
    Ad,
    #[serde(rename = "AP")]
    Ap,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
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
#[cfg_attr(test, derive(ts_rs::TS))]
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
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Champion {
    pub id: String,
    pub key: u32,
    pub tags: Vec<String>,
    pub resource: String,
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub info: OrderedMap<f64>,
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub stats: OrderedMap<f64>,
    #[cfg_attr(test, ts(type = "Role[]"))]
    pub positions: Vec<Role>,
    /// % of games per position; null when the champion has no play rates.
    #[cfg_attr(test, ts(type = "Partial<Record<Role, number>> | null"))]
    pub position_rates: Option<OrderedMap<f64>>,
    pub archetypes: Vec<String>,
    pub attack_type: String,
    pub damage_type: DamageType,
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub ratings: OrderedMap<f64>,
    pub passive_icon: String,
    pub spells: Vec<ChampionSpell>,
    /// Ability trait counts (hardCC, dash, heal…) plus range figures.
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub traits: OrderedMap<f64>,
    /// Missing for champions the fork of Meraki's champions file does not list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub scaling: Option<ChampionScaling>,
    pub icon: String,
}
