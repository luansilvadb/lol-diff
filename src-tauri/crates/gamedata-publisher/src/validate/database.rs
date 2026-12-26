//! A database folder read into the types of the contract, record by record so that a bad one is
//! named.

use std::path::Path;

use gamedata::cdn::codes;
use gamedata::{
    Champion, DbMeta, DbTexts, Item, RuneData, SummonerSpell, DATA_LOCALES, DRAFT_FILE, GEAR_FILE, KITS_FILE, TYPICAL_FILE,
};
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use serde_json::Value;

use super::numbers::nulls;
use super::Reasons;

pub struct Database {
    pub meta: DbMeta,
    pub champions: Vec<Champion>,
    pub items: Vec<Item>,
    pub runes: RuneData,
    pub summoners: Vec<SummonerSpell>,
    /// Per app language.
    pub texts: Vec<(&'static str, DbTexts)>,
    /// The combat sheets and the table of usual builds as they are written: those published may be of
    /// an older reading, which the types of this code need not fit (see `sheets` and `typical`).
    pub kits: Value,
    pub gear: Value,
    pub typical: Value,
    /// Null without the file, as in a release from before there was one: only a candidate needs it.
    pub draft: Value,
}

fn file<T: DeserializeOwned>(folder: &Path, name: &str, reasons: &mut Reasons) -> Option<T> {
    let read = std::fs::read(folder.join(name)).map_err(|e| e.to_string());
    match read.and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string())) {
        Ok(value) => Some(value),
        Err(e) => {
            reasons.add(codes::UNREADABLE, name, format!("{name}: {e}"));
            None
        }
    }
}

// A number that is not finite is written as null: say which, rather than that it did not parse.
fn explain(name: &str, raw: &str, error: serde_json::Error, reasons: &mut Reasons) {
    let value: Value = serde_json::from_str(raw).unwrap_or_default();
    let id = value.get("id").map(Value::to_string).unwrap_or_default();
    let missing = nulls(&value);
    for field in &missing {
        let case = format!("{name} {id}: {field} is not a number");
        reasons.add(codes::BAD_NUMBER, format!("{name} {id} {field}"), case);
    }
    if missing.is_empty() {
        reasons.add(codes::UNREADABLE, format!("{name} {id}"), format!("{name} {id}: {error}"));
    }
}

fn records<T: DeserializeOwned>(folder: &Path, name: &str, reasons: &mut Reasons) -> Option<Vec<T>> {
    let raw: Vec<Box<RawValue>> = file(folder, name, reasons)?;
    let mut all = Vec::with_capacity(raw.len());
    let mut complete = true;
    for record in &raw {
        match serde_json::from_str(record.get()) {
            Ok(record) => all.push(record),
            Err(e) => {
                complete = false;
                explain(name, record.get(), e, reasons);
            }
        }
    }
    complete.then_some(all)
}

/// None when anything does not read; `reasons` then says what.
pub fn read(folder: &Path, reasons: &mut Reasons) -> Option<Database> {
    let meta = file(folder, "meta.json", reasons);
    let champions = records(folder, "champions.json", reasons);
    let items = records(folder, "items.json", reasons);
    let runes = file(folder, "runes.json", reasons);
    let summoners = file(folder, "summoners.json", reasons);
    let kits = file(folder, KITS_FILE, reasons);
    let gear = file(folder, GEAR_FILE, reasons);
    let typical = file(folder, TYPICAL_FILE, reasons);
    let draft = if folder.join(DRAFT_FILE).exists() { file(folder, DRAFT_FILE, reasons) } else { Some(Value::Null) };
    let mut texts = Vec::new();
    for (lang, _) in DATA_LOCALES {
        texts.extend(file(folder, &format!("texts/{lang}.json"), reasons).map(|text| (lang, text)));
    }
    if texts.len() != DATA_LOCALES.len() {
        return None;
    }
    let (meta, champions, items) = (meta?, champions?, items?);
    let (kits, gear, typical, draft) = (kits?, gear?, typical?, draft?);
    Some(Database { meta, champions, items, runes: runes?, summoners: summoners?, texts, kits, gear, typical, draft })
}
