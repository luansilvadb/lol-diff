//! Ahri with something to say in every source, and edits of the fake network the game's files are
//! tested with.

use gamedata_builder::database::{build_database, Options};
use gamedata_builder::source::{Source, FORK};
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

/// `latest` at `patch`, whose folder holds what 15.9's does.
pub fn move_patch(source: &mut FakeSource, patch: &str) {
    source.0.insert(latest_url(), latest(patch));
    let moved: Vec<(String, String)> = source
        .0
        .iter()
        .filter(|(url, _)| url.contains("/15.9/"))
        .map(|(url, answer)| (url.replace("/15.9/", &format!("/{patch}/")), answer.clone()))
        .collect();
    source.0.extend(moved);
}

/// Champions 1 to `count`, each with its own files; the Ahri of the other tests is left out.
pub fn many(count: u32, listed: impl Fn(u32) -> bool, file: impl Fn(u32) -> String) -> FakeSource {
    let mut source = complete();
    let summary: Vec<Value> = (1..=count).map(|n| json!({ "id": n, "alias": format!("C{n:02}") })).collect();
    source.0.insert(client_url("15.9", "default", "champion-summary.json"), json!(summary).to_string());
    let keys: Vec<String> = (1..=count).filter(|&n| listed(n)).map(|n| n.to_string()).collect();
    source.0.insert(listing_url("15.9"), listing(&keys.iter().map(String::as_str).collect::<Vec<_>>()).to_string());
    for n in 1..=count {
        source.0.insert(champion_file_url("15.9", &n.to_string()), file(n));
        source.0.insert(client_url("15.9", "pt_br", &format!("champions/{n}.json")), champion().to_string());
        source.0.insert(record_url("15.9", &format!("c{n:02}")), record_file(&format!("C{n:02}")).to_string());
    }
    source
}
