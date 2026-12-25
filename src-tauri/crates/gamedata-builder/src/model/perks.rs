//! The names the game's records give runes and trees (perks.cdtb.bin.json). The app knows a rune
//! by that name ("PressTheAttack"), which the client's files do not carry.

use std::collections::HashMap;

use serde::de::Error as _;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Error, Result};

pub struct PerkNames {
    pub runes: HashMap<u32, String>,
    pub trees: HashMap<u32, String>,
}

#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "mPerkId")]
    perk_id: Option<u32>,
    #[serde(rename = "mPerkName")]
    perk_name: Option<String>,
    #[serde(rename = "mPerkStyleId")]
    style_id: Option<u32>,
    #[serde(rename = "mPerkStyleName")]
    style_name: Option<String>,
}

pub fn perk_names(bytes: &[u8]) -> Result<PerkNames> {
    let all: HashMap<String, Box<RawValue>> = serde_json::from_slice(bytes)?;
    let mut names = PerkNames { runes: HashMap::new(), trees: HashMap::new() };
    for raw in all.values().filter(|raw| raw.get().starts_with('{')) {
        // Other kinds of entry may use these fields in other shapes; they are not runes.
        let Ok(entry) = serde_json::from_str::<Entry>(raw.get()) else { continue };
        if let (Some(id), Some(name)) = (entry.perk_id, entry.perk_name) {
            names.runes.insert(id, name);
        }
        if let (Some(id), Some(name)) = (entry.style_id, entry.style_name) {
            names.trees.insert(id, name);
        }
    }
    if names.runes.is_empty() || names.trees.is_empty() {
        return Err(Error::custom("the file names no runes or no trees"));
    }
    Ok(names)
}
