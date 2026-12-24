//! A network of canned answers and the small database the TypeScript tests build.

#![allow(dead_code, unused_imports)] // Each test file uses a part of it.

mod game;
mod records;
mod world;

use std::collections::HashMap;
use std::path::PathBuf;

use gamedata_builder::model::{DdChampion, DdItem, DdRuneTree, DdSummoner};
use gamedata_builder::source::{Source, DDRAGON, FORK};
use gamedata_builder::{Error, Result};
use serde_json::{json, Value};

pub use game::*;
pub use records::*;
pub use world::*;

#[derive(Default)]
pub struct FakeSource(pub HashMap<String, String>);

impl Source for FakeSource {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let answer = self.0.get(url).map(|text| text.clone().into_bytes());
        answer.ok_or_else(|| Error::Source { url: url.into(), reason: "offline".into() })
    }
}

pub fn champion() -> Value {
    let spell = |key: &str| {
        json!({ "name": key, "description": "Deals damage.", "cooldownBurn": "7", "costBurn": "60", "rangeBurn": "900",
            "maxrank": if key == "R" { 3 } else { 5 }, "range": [900], "image": { "full": format!("Ahri{key}.png") } })
    };
    json!({ "id": "Ahri", "key": "103", "name": "Ahri", "title": "the Nine-Tailed Fox", "blurb": "A fox.",
        "tags": ["Mage", "Assassin"], "partype": "Mana",
        "info": { "attack": 3, "defense": 4, "magic": 8, "difficulty": 5 }, "stats": { "attackrange": 550 },
        "passive": { "name": "Essence Theft", "description": "Heals.", "image": { "full": "Ahri_P.png" } },
        "spells": (["Q", "W", "E", "R"].map(spell)) })
}

pub fn item() -> Value {
    json!({ "name": "Boots", "description": "<stats>25 Move Speed</stats>", "tags": ["Boots"], "into": ["3006"],
        "gold": { "base": 300, "total": 300, "sell": 210, "purchasable": true }, "maps": { "11": true } })
}

pub fn runes() -> Value {
    json!([{ "id": 8100, "key": "Domination", "name": "Domination", "icon": "perk-images/Styles/7200_Domination.png",
        "slots": [{ "runes": [{ "id": 8112, "key": "Electrocute", "name": "Electrocute", "icon": "perk-images/E.png", "shortDesc": "Burst." }] }] }])
}

pub fn spells() -> Value {
    json!({ "SummonerFlash": { "id": "SummonerFlash", "key": "4", "name": "Flash", "description": "Blink.",
        "cooldownBurn": "300", "modes": ["CLASSIC"], "image": { "full": "SummonerFlash.png" } } })
}

pub fn parsed_champion(value: Value) -> DdChampion {
    serde_json::from_value(value).unwrap()
}

pub fn parsed_item(value: Value) -> DdItem {
    serde_json::from_value(value).unwrap()
}

pub fn parsed_runes() -> Vec<DdRuneTree> {
    serde_json::from_value(runes()).unwrap()
}

pub fn parsed_spells() -> gamedata::OrderedMap<DdSummoner> {
    serde_json::from_value(spells()).unwrap()
}

/// Every source file of a world with Ahri alone, whom the fork and the position rates do not
/// know yet.
pub fn network() -> FakeSource {
    let mut files = HashMap::new();
    files.insert(format!("{DDRAGON}/api/versions.json"), json!(["15.9.1", "15.8.1"]));
    for locale in ["en_US", "pt_BR"] {
        let base = format!("{DDRAGON}/cdn/15.9.1/data/{locale}");
        files.insert(format!("{base}/championFull.json"), json!({ "data": { "Ahri": champion() } }));
        files.insert(format!("{base}/item.json"), json!({ "data": { "1001": item() } }));
        files.insert(format!("{base}/runesReforged.json"), runes());
        files.insert(format!("{base}/summoner.json"), json!({ "data": spells() }));
    }
    files.insert(format!("{FORK}/champions.json"), json!({}));
    let (key, boots) = item_entry(1001, json!({}));
    files.insert(records_url("15.9"), json!({ key: boots }));
    for locale in ["en_us", "pt_br"] {
        files.insert(strings_url("15.9", locale), json!({ "entries": { tooltip_key(1001): composed("", "") } }));
    }
    let mut source = FakeSource(files.into_iter().map(|(url, value)| (url, value.to_string())).collect());
    source.0.insert(statistics_url("15.9"), statistics(&no_rates()));
    source.0.insert(listing_url("15.9"), listing(&["103"]).to_string());
    source.0.insert(champion_file_url("15.9", "103"), game_champion().to_string());
    source
}

/// An empty folder inside the Cargo target directory.
pub fn folder(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}
