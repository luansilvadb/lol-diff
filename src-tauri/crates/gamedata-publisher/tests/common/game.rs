//! What the game's files say about the fake world: a file for every champion, agreeing with Data
//! Dragon, pick rates that list nobody and item records without effects until `add_optional_data`.
//! The addresses are written out: they are part of what the tests check.

use std::collections::{BTreeMap, BTreeSet};

use gamedata_publisher::files::sha256;
use serde_json::{json, Map, Value};

use super::World;

const HOST: &str = "https://raw.communitydragon.org";
const CHAMPIONS: &str = "plugins/rcp-be-lol-game-data/global/default/v1/champions";

#[derive(Clone)]
pub struct Game {
    /// Position -> champion key -> fraction of the position's picks.
    pub rates: Value,
    /// Champion files other than the usual one, by champion key.
    pub changed: BTreeMap<String, Value>,
    /// Champion keys without a file.
    pub missing: BTreeSet<String>,
    /// Whether the item records and tooltips carry an effect.
    pub effects: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self { rates: no_rates(), changed: BTreeMap::new(), missing: BTreeSet::new(), effects: false }
    }
}

pub fn no_rates() -> Value {
    json!({ "TOP": {}, "JUNGLE": {}, "MIDDLE": {}, "BOTTOM": {}, "SUPPORT": {} })
}

pub fn champion_file() -> Value {
    json!({ "tacticalInfo": { "damageType": "kMagic", "attackType": "ranged", "difficulty": 2 },
        "playstyleInfo": { "damage": 3, "durability": 2, "crowdControl": 2, "mobility": 2, "utility": 2 } })
}

pub fn listing_url(patch: &str) -> String {
    format!("{HOST}/json/{patch}/{CHAMPIONS}/")
}

pub fn champions_folder(patch: &str) -> String {
    format!("{HOST}/{patch}/{CHAMPIONS}/")
}

pub fn champion_file_url(patch: &str, key: &str) -> String {
    format!("{HOST}/{patch}/{CHAMPIONS}/{key}.json")
}

pub fn records_url(patch: &str) -> String {
    format!("{HOST}/{patch}/game/items.cdtb.bin.json")
}

pub fn strings_url(patch: &str, locale: &str) -> String {
    format!("{HOST}/{patch}/game/{locale}/data/menu/en_us/lol.stringtable.json")
}

pub fn statistics_url(patch: &str) -> String {
    let script = "rcp-fe-lol-champion-statistics";
    format!("{HOST}/{patch}/plugins/{script}/global/default/{script}.js")
}

impl World {
    // Every item of the world, with its record and its tooltip in both string tables.
    fn item_files(&self, patch: &str) -> Vec<(String, String)> {
        let passive = if self.game.effects { "<passive>Amp</passive><br>Deal @Amp@% increased damage." } else { "" };
        let tooltip = format!(
            "<mainText><section></section><section></section><section>{passive}</section><section></section><section></section></mainText>"
        );
        let mut records = Map::new();
        let mut strings = Map::new();
        for id in self.items.keys() {
            let key = format!("Item_{id}_Shop");
            records.insert(format!("Items/{id}"), json!({ "mDataValues": [{ "mName": "Amp", "mValue": 10 }],
                "mItemDataClient": { "mShopTooltip": key } }));
            strings.insert(key.to_lowercase(), json!(tooltip));
        }
        let strings = json!({ "entries": strings, "revision": self.revision }).to_string();
        let mut files = vec![(records_url(patch), Value::Object(records).to_string())];
        files.extend(["en_us", "pt_br"].map(|locale| (strings_url(patch, locale), strings.clone())));
        files
    }

    /// The folder of the version's patch: item files, champion files, their listing and the
    /// statistics.
    pub(super) fn game_files(&self) -> Vec<(String, String)> {
        let patch = self.version.rsplit_once('.').map_or(self.version.as_str(), |(patch, _)| patch);
        let mut files = self.item_files(patch);
        let mut listing = Vec::new();
        for champion in self.champions.values() {
            let key = champion["key"].as_str().unwrap();
            if self.game.missing.contains(key) {
                continue;
            }
            let file = self.game.changed.get(key).cloned().unwrap_or_else(champion_file).to_string();
            // The real listing gives a date; here the content stands in for it.
            listing.push(json!({ "name": format!("{key}.json"), "type": "file",
                "mtime": sha256(file.as_bytes()), "size": file.len() }));
            files.push((champion_file_url(patch, key), file));
        }
        files.push((listing_url(patch), Value::Array(listing).to_string()));
        files.push((statistics_url(patch), format!("x=JSON.parse('{}')", self.game.rates)));
        files
    }
}
