//! Puts the verdict into the files of the database, touching nothing else: a record left alone
//! keeps its bytes, so a run that finds nothing new still finds the published database.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

type Raw = Box<RawValue>;
type Object = BTreeMap<String, Raw>;

/// gear.json, sheet by sheet, its fields in the order they are written.
#[derive(Deserialize, Serialize)]
pub(super) struct GearFile {
    pub patch: Raw,
    pub items: Vec<Raw>,
    pub runes: Vec<Raw>,
    pub shards: Vec<Raw>,
    pub spells: Vec<Raw>,
}

#[derive(Deserialize)]
struct Numbered {
    id: u32,
}

/// The number of a sheet of gear.
pub(super) fn id(sheet: &RawValue) -> Option<u32> {
    serde_json::from_str::<Numbered>(sheet.get()).ok().map(|sheet| sheet.id)
}

// Both work on the text of an object: parsing it again would reorder its keys.
fn after(object: &str, member: &str) -> String {
    let body = object.trim_end().strip_suffix('}').unwrap_or(object);
    let comma = if body.trim_end().ends_with('{') { "" } else { "," };
    format!("{body}{comma}{member}}}")
}

fn before(object: &str, member: &str) -> String {
    let body = object.trim_start().strip_prefix('{').unwrap_or(object);
    let comma = if body.trim_start().starts_with('}') { "" } else { "," };
    format!("{{{member}{comma}{body}")
}

/// `sheet` with what the proof remembers of it. One that already has it is left as it is.
pub(super) fn proved(sheet: Raw, proof: &serde_json::Value) -> Raw {
    let known = serde_json::from_str::<Object>(sheet.get()).is_ok_and(|fields| fields.contains_key("proof"));
    if known {
        return sheet;
    }
    let text = after(sheet.get(), &format!("\"proof\":{proof}"));
    RawValue::from_string(text).unwrap_or(sheet)
}

// None when nothing under `record` is one of `targets`, so that it keeps its bytes.
fn marked(record: &RawValue, targets: &BTreeMap<String, Vec<String>>) -> Option<Raw> {
    let text = record.get();
    if let Ok(list) = serde_json::from_str::<Vec<Raw>>(text) {
        let found: Vec<Option<Raw>> = list.iter().map(|one| marked(one, targets)).collect();
        if found.iter().all(Option::is_none) {
            return None;
        }
        let list: Vec<Raw> = list.into_iter().zip(found).map(|(one, found)| found.unwrap_or(one)).collect();
        return serde_json::value::to_raw_value(&list).ok();
    }
    let mut fields = serde_json::from_str::<Object>(text).ok()?;
    if let Some(listed) = fields.get("id").and_then(|id| targets.get(id.get().trim_matches('"'))) {
        let member = format!("\"underStudy\":{}", serde_json::to_string(listed).ok()?);
        return RawValue::from_string(before(text, &member)).ok();
    }
    // A tree of runes has a number of its own and holds the runes.
    let mut changed = false;
    for value in fields.values_mut() {
        if let Some(found) = marked(value, targets) {
            *value = found;
            changed = true;
        }
    }
    changed.then(|| serde_json::value::to_raw_value(&fields).ok()).flatten()
}

/// Writes `underStudy` into the records of `file` whose id is one of `targets`.
pub(super) fn mark(file: &mut String, targets: &BTreeMap<String, Vec<String>>) -> serde_json::Result<()> {
    if targets.is_empty() {
        return Ok(());
    }
    let record: Raw = serde_json::from_str(file)?;
    if let Some(found) = marked(&record, targets) {
        *file = found.get().to_string();
    }
    Ok(())
}
