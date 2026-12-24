//! Ahri with something to say in every source, and edits of the fake network the game's files are
//! tested with.

use gamedata_builder::database::{build_database, Options};
use gamedata_builder::source::{Source, DDRAGON, FORK};
use gamedata_builder::Result;
use serde_json::{json, Value};

use super::*;

/// The champions of a build and its warnings.
pub fn built(source: &dyn Source, name: &str) -> Result<(Vec<Value>, Vec<String>)> {
    let out = folder(name);
    let report = build_database(source, &Options { out: &out, icons: false }, &|_| {})?;
    let champions = std::fs::read(out.join("champions.json")).unwrap();
    Ok((serde_json::from_slice(&champions).unwrap(), report.warnings))
}

pub fn fork_champion() -> Value {
    let damage = json!({ "attribute": "Magic Damage", "modifiers": [{ "values": [75], "units": ["% AP"] }] });
    json!({ "Ahri": { "resource": "ENERGY", "roles": ["BURST", "MAGE"], "adaptiveType": "PHYSICAL_DAMAGE",
        "positions": ["MIDDLE"], "attackType": "MELEE",
        "abilities": { "Q": [{ "effects": [{ "description": "Deals damage.", "leveling": [damage] }] }] } } })
}

/// Ahri picked mid and bot, listed by every source.
pub fn complete() -> FakeSource {
    let mut source = network();
    let mut rates = no_rates();
    rates["MIDDLE"]["103"] = json!(0.05421);
    rates["BOTTOM"]["103"] = json!(0.00999);
    source.0.insert(statistics_url("15.9"), statistics(&rates));
    source.0.insert(format!("{FORK}/champions.json"), fork_champion().to_string());
    source
}

/// Data Dragon at `version`, with the data it had at 15.9.1.
pub fn move_data_dragon(source: &mut FakeSource, version: &str) {
    source.0.insert(format!("{DDRAGON}/api/versions.json"), json!([version]).to_string());
    for locale in ["en_US", "pt_BR"] {
        for file in ["championFull.json", "item.json", "runesReforged.json", "summoner.json"] {
            let answer = source.0[&format!("{DDRAGON}/cdn/15.9.1/data/{locale}/{file}")].clone();
            source.0.insert(format!("{DDRAGON}/cdn/{version}/data/{locale}/{file}"), answer);
        }
    }
}

/// Champions 1 to `count`, each with its own file; the Ahri of the other tests is left out.
pub fn many(count: u32, listed: impl Fn(u32) -> bool, file: impl Fn(u32) -> String) -> FakeSource {
    let mut source = complete();
    let champions: serde_json::Map<String, Value> = (1..=count)
        .map(|n| {
            let mut one = champion();
            one["id"] = json!(format!("C{n:02}"));
            one["key"] = json!(n.to_string());
            (format!("C{n:02}"), one)
        })
        .collect();
    for locale in ["en_US", "pt_BR"] {
        let url = format!("{DDRAGON}/cdn/15.9.1/data/{locale}/championFull.json");
        source.0.insert(url, json!({ "data": champions }).to_string());
    }
    let keys: Vec<String> = (1..=count).filter(|&n| listed(n)).map(|n| n.to_string()).collect();
    source.0.insert(listing_url("15.9"), listing(&keys.iter().map(String::as_str).collect::<Vec<_>>()).to_string());
    for n in 1..=count {
        source.0.insert(champion_file_url("15.9", &n.to_string()), file(n));
    }
    source
}
