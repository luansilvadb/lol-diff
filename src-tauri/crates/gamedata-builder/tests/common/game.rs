//! The game's files as CommunityDragon serves them. The addresses are written out: they are part
//! of what the tests check.

use serde_json::{json, Value};

pub const HOST: &str = "https://raw.communitydragon.org";
const CLIENT: &str = "plugins/rcp-be-lol-game-data/global";
const STATISTICS: &str = "plugins/rcp-fe-lol-champion-statistics";

pub fn latest_url() -> String {
    format!("{HOST}/latest/content-metadata.json")
}

pub fn latest(patch: &str) -> String {
    json!({ "version": format!("{patch}.6000000+branch.releases.content.release") }).to_string()
}

/// `locale` is the client's folder of a language: "default" or "pt_br".
pub fn client_url(patch: &str, locale: &str, name: &str) -> String {
    format!("{HOST}/{patch}/{CLIENT}/{locale}/v1/{name}")
}

pub fn champion_file_url(patch: &str, key: &str) -> String {
    client_url(patch, "default", &format!("champions/{key}.json"))
}

pub fn champions_folder(patch: &str) -> String {
    client_url(patch, "default", "champions/")
}

/// `name` is the champion's alias in lower case.
pub fn record_url(patch: &str, name: &str) -> String {
    format!("{HOST}/{patch}/game/data/characters/{name}/{name}.bin.json")
}

pub fn records_url(patch: &str) -> String {
    format!("{HOST}/{patch}/game/items.cdtb.bin.json")
}

pub fn perks_url(patch: &str) -> String {
    format!("{HOST}/{patch}/game/perks.cdtb.bin.json")
}

pub fn shared_url(patch: &str) -> String {
    format!("{HOST}/{patch}/game/shared.cdtb.bin.json")
}

pub fn rift_url(patch: &str) -> String {
    format!("{HOST}/{patch}/game/data/maps/shipping/map11/map11.bin.json")
}

/// `locale` in lower case, as the folders are named.
pub fn strings_url(patch: &str, locale: &str) -> String {
    format!("{HOST}/{patch}/game/{locale}/data/menu/en_us/lol.stringtable.json")
}

pub fn statistics_url(patch: &str) -> String {
    format!("{HOST}/{patch}/{STATISTICS}/global/default/rcp-fe-lol-champion-statistics.js")
}

/// The list of the champion files.
pub fn listing_url(patch: &str) -> String {
    format!("{HOST}/json/{patch}/{CLIENT}/default/v1/champions/")
}

/// Every list that says what the patch holds.
pub fn watched(patch: &str) -> Vec<String> {
    let mut folders: Vec<String> = ["", "game/", "game/data/maps/shipping/map11/"].map(String::from).into();
    folders.push(format!("{STATISTICS}/global/default/"));
    for (game, client) in [("pt_br", "pt_br"), ("en_us", "default")] {
        folders.push(format!("game/{game}/data/menu/en_us/"));
        folders.push(format!("{CLIENT}/{client}/v1/"));
        folders.push(format!("{CLIENT}/{client}/v1/champions/"));
    }
    folders.iter().map(|folder| format!("{HOST}/json/{patch}/{folder}")).collect()
}

pub fn listing(keys: &[&str]) -> Value {
    let file = |key: &&str| {
        json!({ "name": format!("{key}.json"), "type": "file", "mtime": "Wed, 16 Dec 2026 03:52:48 GMT",
            "size": 810 })
    };
    Value::Array(keys.iter().map(file).collect())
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
