//! Rune page, summoner spells and skill order.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RecommendedRunes {
    pub primary_style_id: u32,
    pub sub_style_id: u32,
    pub selected_perk_ids: Vec<u32>,
    // Keys of the texts that say why this page.
    pub reasons: Vec<String>,
}

// None for a champion nobody has described yet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Spells {
    pub ids: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SkillOrder {
    // The keys that are a matter of choice, by which has its last rank first.
    pub max: Vec<String>,
    // The ability to level at each level 1–18; null for a champion nobody has described yet.
    pub levels: Option<Vec<String>>,
}
