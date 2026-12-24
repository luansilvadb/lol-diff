//! The game's files as CommunityDragon serves them. The addresses are written out: they are part
//! of what the tests check.

use serde_json::{json, Value};

const HOST: &str = "https://raw.communitydragon.org";
const CHAMPIONS: &str = "plugins/rcp-be-lol-game-data/global/default/v1/champions";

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

/// `locale` in lower case, as the folders are named.
pub fn strings_url(patch: &str, locale: &str) -> String {
    format!("{HOST}/{patch}/game/{locale}/data/menu/en_us/lol.stringtable.json")
}

pub fn statistics_url(patch: &str) -> String {
    let script = "rcp-fe-lol-champion-statistics";
    format!("{HOST}/{patch}/plugins/{script}/global/default/{script}.js")
}

pub fn listing(keys: &[&str]) -> Value {
    let file = |key: &&str| {
        json!({ "name": format!("{key}.json"), "type": "file", "mtime": "Wed, 16 Dec 2026 03:52:48 GMT", "size": 810 })
    };
    Value::Array(keys.iter().map(file).collect())
}

/// Ahri's file, cut to what is read and a little more.
pub fn game_champion() -> Value {
    json!({ "id": 103, "name": "Ahri", "roles": ["mage"],
        "tacticalInfo": { "style": 10, "difficulty": 2, "damageType": "kMagic", "attackType": "ranged" },
        "playstyleInfo": { "damage": 3, "durability": 1, "crowdControl": 2, "mobility": 3, "utility": 1 } })
}

pub fn no_rates() -> Value {
    json!({ "SUPPORT": {}, "JUNGLE": {}, "MIDDLE": {}, "TOP": {}, "BOTTOM": {} })
}

/// The statistics script: the rates as a string literal inside minified code.
pub fn statistics(rates: &Value) -> String {
    format!(
        r#"(()=>{{"use strict";var O=[,(O,e)=>{{e.JADE={{60001:["MIDDLE"]}}}},O=>{{O.exports=JSON.parse('{rates}')}}]}})();"#
    )
}
