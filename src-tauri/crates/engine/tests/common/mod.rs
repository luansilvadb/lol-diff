//! Shared by the ported tests: the slim database in tests/data and short builders.
// Each test binary uses its own part of these.
#![allow(dead_code)]

pub mod made_up;
#[path = "../../../coach/tests/common/strengths.rs"]
pub mod strengths;

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use engine::Db;
use gamedata::{Champion, Item};
use serde::de::DeserializeOwned;
use serde_json::Value;

pub fn db() -> Db {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
    let db = Db::read(|file| fs::read_to_string(dir.join(file)).ok());
    assert!(!db.champions().is_empty() && !db.items().is_empty(), "the test database did not load");
    db
}

/// The same with champions as strong as this.
pub fn with_strength(hand: &strengths::Hand) -> Db {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
    Db::read(|file| match file {
        "strength.json" => serde_json::to_string(&hand.table).ok(),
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

pub fn parse<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).expect("a value of the type")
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
