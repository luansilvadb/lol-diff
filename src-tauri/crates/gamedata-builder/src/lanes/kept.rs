//! lanes.json as it is kept with the code: counted once from saved matches (`npm run count-lanes`),
//! mended by hand from then on, and so written with the names of things.

use std::collections::BTreeMap;

use gamedata::{DamageType, OrderedMap};
use serde::Deserialize;

const LANES: &str = include_str!("../../data/lanes.json");

#[derive(Deserialize)]
pub struct Kept {
    /// What was sold when it was counted: anything else is new.
    pub items: Vec<String>,
    pub champions: BTreeMap<String, KeptChampion>,
}

#[derive(Deserialize)]
pub struct KeptChampion {
    /// The type its builds deal, which the game leaves open for some.
    pub damage: DamageType,
    /// The most played first.
    pub lanes: OrderedMap<KeptLane>,
}

/// As `gamedata::LaneStart`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptLane {
    pub runes: Vec<String>,
    pub shards: Vec<u32>,
    pub spells: Vec<String>,
    pub skills: String,
    pub start: String,
    pub boots: OrderedMap<f64>,
    pub boots_after: usize,
    pub first: OrderedMap<f64>,
    pub later: OrderedMap<f64>,
}

impl Kept {
    pub fn read() -> serde_json::Result<Kept> {
        serde_json::from_str(LANES)
    }
}
