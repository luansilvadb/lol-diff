//! The parts of Data Dragon's files the builder reads.

use gamedata::{GoldValue, OrderedMap};
use serde::Deserialize;

/// championFull.json, item.json and summoner.json keep their records under `data`.
#[derive(Deserialize)]
pub struct DataFile<T> {
    pub data: OrderedMap<T>,
}

#[derive(Deserialize)]
pub struct Image {
    pub full: String,
}

#[derive(Deserialize)]
pub struct DdChampion {
    pub id: String,
    /// The numeric id, as a text.
    pub key: String,
    pub name: String,
    pub title: String,
    pub blurb: String,
    pub allytips: Option<Vec<String>>,
    pub enemytips: Option<Vec<String>>,
    pub tags: Vec<String>,
    pub partype: String,
    pub info: OrderedMap<f64>,
    pub stats: OrderedMap<f64>,
    pub passive: DdPassive,
    pub spells: Vec<DdSpell>,
}

#[derive(Deserialize)]
pub struct DdPassive {
    pub name: String,
    pub description: String,
    pub image: Image,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DdSpell {
    pub name: String,
    pub description: String,
    pub tooltip: Option<String>,
    pub leveltip: Option<LevelTip>,
    pub cooldown_burn: String,
    pub cost_burn: String,
    pub range_burn: String,
    pub maxrank: u32,
    pub cost_type: Option<String>,
    pub range: Option<Vec<f64>>,
    pub image: Image,
}

#[derive(Deserialize)]
pub struct LevelTip {
    pub label: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DdItem {
    pub name: String,
    pub description: Option<String>,
    pub plaintext: Option<String>,
    pub gold: OrderedMap<GoldValue>,
    pub tags: Option<Vec<String>>,
    pub from: Option<Vec<String>>,
    pub into: Option<Vec<String>>,
    pub maps: Option<OrderedMap<bool>>,
    pub required_champion: Option<String>,
    pub required_ally: Option<String>,
    pub hide_from_all: Option<bool>,
}

#[derive(Deserialize)]
pub struct DdRuneTree {
    pub id: u32,
    pub key: String,
    pub name: String,
    pub icon: String,
    pub slots: Vec<DdRuneSlot>,
}

#[derive(Deserialize)]
pub struct DdRuneSlot {
    pub runes: Vec<DdRune>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DdRune {
    pub id: u32,
    pub key: String,
    pub name: String,
    pub icon: String,
    pub short_desc: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DdSummoner {
    pub id: String,
    /// The numeric id, as a text.
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub cooldown_burn: String,
    pub modes: Vec<String>,
    pub image: Image,
}
