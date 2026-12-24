//! The parts of champions.json the builder reads, from the fork of Meraki's generator that is
//! still updated.

use std::collections::HashMap;

use serde::Deserialize;

/// One champion of champions.json.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MerakiChampion {
    pub resource: String,
    pub roles: Vec<String>,
    /// The stat adaptive force goes to: not the damage type, which the game's own file gives.
    pub adaptive_type: Option<String>,
    pub positions: Vec<String>,
    /// The ability forms of each slot (P, Q, W, E, R).
    pub abilities: Option<HashMap<String, Vec<AbilityForm>>>,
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
