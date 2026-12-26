//! Shared by the ported tests: the slim database in tests/data and short builders.
// Each test binary uses its own part of these.
#![allow(dead_code)]

pub mod made_up;
#[path = "../../../coach/tests/common/pairs.rs"]
pub mod pairs;

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use engine::builds::Setup;
use engine::{Build, BuildRequest, Db, Threats};
use gamedata::{Champion, Item};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

pub fn db() -> Db {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
    let db = Db::read(|file| fs::read_to_string(dir.join(file)).ok());
    assert!(!db.champions().is_empty() && !db.items().is_empty(), "the test database did not load");
    db
}

/// The same with these pairs of champions.
pub fn with_pairs(hand: &pairs::Hand) -> Db {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
    Db::read(|file| match file {
        "draft.json" => serde_json::to_string(&hand.table()).ok(),
        file => fs::read_to_string(dir.join(file)).ok(),
    })
}

/// The same with a table that says which runes a few champions usually take.
pub fn with_pages() -> Db {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
    let build = |keystone: u32| json!({ "start": [], "order": [], "runes": [keystone, 8139, 8140, 8135, 8226, 8210],
        "shards": [], "spells": [], "skills": "", "ties": [] });
    let builds = json!({ "Syndra": { "MIDDLE": build(8112) }, "Zed": { "MIDDLE": build(8112), "JUNGLE": build(8010) } });
    let typical = json!({ "patch": "1.1", "cast": {}, "builds": builds, "ranks": {} });
    let gear = json!({ "patch": "1.1", "items": [], "runes": [], "shards": [], "spells": [] });
    Db::read(|file| match file {
        "kits.json" => Some("{}".into()),
        "gear.json" => Some(gear.to_string()),
        "typical.json" => Some(typical.to_string()),
        file => fs::read_to_string(dir.join(file)).ok(),
    })
}

pub fn champ<'a>(db: &'a Db, id: &str) -> &'a Champion {
    db.champion(id).unwrap_or_else(|| panic!("no champion {id}"))
}

// The legendary of that name; the Arena and ARAM copies share names with it.
pub fn item<'a>(db: &'a Db, name: &str) -> &'a Item {
    let named = |i: &&Item| i.name_en == name;
    let legendary = db.items().iter().find(|i| named(i) && i.category == "legendary");
    legendary.or_else(|| db.items().iter().find(named)).unwrap_or_else(|| panic!("no item {name}"))
}

pub fn id(db: &Db, name: &str) -> u32 {
    item(db, name).id
}

pub fn ids(db: &Db, names: &[&str]) -> Vec<u32> {
    names.iter().map(|name| id(db, name)).collect()
}

pub fn name(db: &Db, id: u32) -> &str {
    &db.item(id).unwrap_or_else(|| panic!("no item {id}")).name_en
}

pub fn stat(db: &Db, id: u32, key: &str) -> f64 {
    db.item(id).and_then(|i| i.features.stats.get(key)).copied().unwrap_or(0.0)
}

pub fn flag(db: &Db, id: u32, key: &str) -> bool {
    db.item(id).is_some_and(|i| i.features.flags.get(key) == Some(&true))
}

pub fn parse<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).expect("a value of the type")
}

/// The string an enum serializes to.
pub fn text<T: Serialize>(value: T) -> String {
    serde_json::to_value(value).ok().and_then(|v| v.as_str().map(String::from)).expect("a string")
}

/// A build with nothing recommended yet.
pub fn setup(db: &Db, request: Value) -> Build {
    let request: BuildRequest = parse(request);
    Setup::of(db, &request).expect("a setup").build(&request)
}

pub fn calm() -> Threats {
    Threats { ad: 0.5, ap: 0.5, ..Threats::default() }
}

/// The keys some language of the app does not translate.
pub fn missing_in_languages(keys: &[String]) -> Vec<String> {
    let lang = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/lang");
    let dictionaries = ["pt-BR.json", "en.json"].map(|file| {
        let text = fs::read_to_string(lang.join(file)).expect("a language file");
        serde_json::from_str::<HashMap<String, Value>>(&text).expect("a flat dictionary")
    });
    let missing = dictionaries.iter().flat_map(|d| keys.iter().filter(|key| !d.contains_key(*key)));
    missing.cloned().collect()
}
