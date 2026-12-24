//! The translated texts of one language (texts/<lang>.json).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::OrderedMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassiveText {
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpellText {
    pub name: String,
    pub description: String,
    pub cost_type: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChampionTexts {
    pub name: String,
    pub title: String,
    pub blurb: String,
    pub allytips: Vec<String>,
    pub enemytips: Vec<String>,
    pub passive: PassiveText,
    pub spells: Vec<SpellText>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemText {
    pub name: String,
    pub plaintext: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuneText {
    pub name: String,
    /// Rune trees have a name only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SummonerText {
    pub name: String,
    pub description: String,
}

/// Items and runes are keyed by their numeric ids (written in numeric order); champions by id
/// and summoner spells by the number Riot calls their key.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DbTexts {
    pub champions: OrderedMap<ChampionTexts>,
    pub items: BTreeMap<u32, ItemText>,
    pub runes: BTreeMap<u32, RuneText>,
    pub summoners: OrderedMap<SummonerText>,
}
