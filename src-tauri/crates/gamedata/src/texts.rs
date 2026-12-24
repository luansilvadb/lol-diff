//! The translated texts of one language (texts/<lang>.json).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ItemEffectText, OrderedMap};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PassiveText {
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SpellText {
    pub name: String,
    pub description: String,
    pub cost_type: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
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
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ItemText {
    pub name: String,
    pub plaintext: String,
    pub description: String,
    /// The passives and actives with their numbers. Missing for items without effects and for
    /// those with a number the builder cannot work out: the description is all there is then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub effects: Option<Vec<ItemEffectText>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct RuneText {
    pub name: String,
    /// Rune trees have a name only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SummonerText {
    pub name: String,
    pub description: String,
}

/// Items and runes are keyed by their numeric ids (written in numeric order); champions by id
/// and summoner spells by the number Riot calls their key.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DbTexts {
    #[cfg_attr(test, ts(type = "Record<string, ChampionTexts>"))]
    pub champions: OrderedMap<ChampionTexts>,
    #[cfg_attr(test, ts(type = "Record<number, ItemText>"))]
    pub items: BTreeMap<u32, ItemText>,
    #[cfg_attr(test, ts(type = "Record<number, RuneText>"))]
    pub runes: BTreeMap<u32, RuneText>,
    #[cfg_attr(test, ts(type = "Record<string, SummonerText>"))]
    pub summoners: OrderedMap<SummonerText>,
}
