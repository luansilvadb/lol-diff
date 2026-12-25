//! What Summoner's Rift sells and which summoner spells it has, from the map's records
//! (map11.bin.json). The map's modes name lists of items; the shop of the rift is all of them.

use std::collections::{HashMap, HashSet};

use serde::de::Error as _;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Error, Result};

pub struct Rift {
    pub items: HashSet<u32>,
    /// The script names of the spells of the classic mode, such as "SummonerFlash".
    pub spells: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    #[serde(rename = "__type", default)]
    kind: String,
    #[serde(rename = "mModeName", default)]
    mode: String,
    #[serde(rename = "itemLists", default)]
    item_lists: Vec<String>,
    #[serde(rename = "mGameplayConfig", default)]
    gameplay_config: String,
    #[serde(rename = "mItems", default)]
    items: Vec<String>,
    #[serde(rename = "mSummonerSpells", default)]
    spells: Vec<String>,
}

const MODE: &str = "GameModeMapData";

// The entries with a type read here; the others have fields of the same names in other shapes.
fn entries(bytes: &[u8]) -> Result<HashMap<String, Entry>> {
    #[derive(Deserialize)]
    struct Typed {
        #[serde(rename = "__type", default)]
        kind: String,
    }
    let all: HashMap<String, Box<RawValue>> = serde_json::from_slice(bytes)?;
    let mut read = HashMap::new();
    for (path, raw) in all.into_iter().filter(|(_, raw)| raw.get().starts_with('{')) {
        let kind = serde_json::from_str::<Typed>(raw.get())?.kind;
        if matches!(kind.as_str(), MODE | "GameModeItemList" | "GameplayConfig") {
            read.insert(path, serde_json::from_str(raw.get())?);
        }
    }
    Ok(read)
}

pub fn rift(bytes: &[u8]) -> Result<Rift> {
    let entries = entries(bytes)?;
    let modes = || entries.values().filter(|entry| entry.kind == MODE);
    let ids = |list: &String| entries.get(list).map(|list| list.items.as_slice()).unwrap_or_default();
    let items: HashSet<u32> = modes()
        .flat_map(|mode| &mode.item_lists)
        .flat_map(ids)
        .filter_map(|item| item.rsplit('/').next()?.parse().ok())
        .collect();
    let classic = modes().find(|mode| mode.mode == "CLASSIC");
    let config = classic.and_then(|mode| entries.get(&mode.gameplay_config));
    let spells: Vec<String> = config
        .map(|config| config.spells.iter().filter_map(|spell| Some(spell.rsplit('/').next()?.to_string())).collect())
        .unwrap_or_default();
    if items.is_empty() {
        return Err(Error::custom("the map's modes list no items"));
    }
    if spells.is_empty() {
        return Err(Error::custom("the classic mode lists no summoner spells"));
    }
    Ok(Rift { items, spells })
}
