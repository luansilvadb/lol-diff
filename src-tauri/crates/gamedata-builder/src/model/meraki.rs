//! The parts of Meraki Analytics' files the builder reads.

use std::collections::HashMap;

use gamedata::OrderedMap;
use serde::Deserialize;

/// One champion of champions.json.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MerakiChampion {
    pub resource: String,
    pub roles: Vec<String>,
    pub attack_type: String,
    pub adaptive_type: Option<String>,
    pub positions: Vec<String>,
    pub attribute_ratings: Option<AttributeRatings>,
    /// The ability forms of each slot (P, Q, W, E, R).
    pub abilities: Option<HashMap<String, Vec<AbilityForm>>>,
}

#[derive(Deserialize, Default)]
pub struct AttributeRatings {
    pub damage: Option<f64>,
    pub toughness: Option<f64>,
    pub control: Option<f64>,
    pub mobility: Option<f64>,
    pub utility: Option<f64>,
    pub difficulty: Option<f64>,
}

#[derive(Deserialize)]
pub struct AbilityForm {
    pub effects: Option<Vec<AbilityEffect>>,
}

#[derive(Deserialize)]
pub struct AbilityEffect {
    pub description: Option<String>,
    pub leveling: Option<Vec<LevelingRow>>,
}

#[derive(Deserialize)]
pub struct LevelingRow {
    pub attribute: Option<String>,
    pub modifiers: Option<Vec<Modifier>>,
}

/// One value per rank, each with its unit.
#[derive(Deserialize)]
pub struct Modifier {
    pub values: Option<Vec<Option<f64>>>,
    pub units: Option<Vec<Option<String>>>,
}

/// championrates.json: per champion key, the play rate of each position.
#[derive(Deserialize)]
pub struct RatesFile {
    pub data: HashMap<String, OrderedMap<Rate>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rate {
    pub play_rate: Option<f64>,
}

/// One item of items.json.
#[derive(Deserialize)]
pub struct MerakiItem {
    pub passives: Option<Vec<MerakiEffect>>,
    pub active: Option<Vec<MerakiEffect>>,
}

#[derive(Deserialize)]
pub struct MerakiEffect {
    pub name: Option<String>,
    /// League wiki markup.
    pub effects: Option<String>,
}
