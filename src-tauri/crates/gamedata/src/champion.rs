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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Champion {
    pub id: String,
    pub key: u32,
    pub tags: Vec<String>,
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub info: OrderedMap<f64>,
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub stats: OrderedMap<f64>,
    #[cfg_attr(test, ts(type = "Role[]"))]
    pub positions: Vec<Role>,
    /// % of games per position; null when the champion has no play rates.
    #[cfg_attr(test, ts(type = "Partial<Record<Role, number>> | null"))]
    pub position_rates: Option<OrderedMap<f64>>,
    pub attack_type: String,
    pub damage_type: DamageType,
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub ratings: OrderedMap<f64>,
    pub passive_icon: String,
    pub spells: Vec<ChampionSpell>,
    /// Ability trait counts (hardCC, dash, heal…) plus range figures.
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub traits: OrderedMap<f64>,
    pub icon: String,
}
