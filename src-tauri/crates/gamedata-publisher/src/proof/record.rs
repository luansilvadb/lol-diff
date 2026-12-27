//! Whether the game says the same of a record in two databases, going by what the databases
//! themselves hold of it: numbers, costs and official texts. What statistics say of a champion
//! (lanes, archetypes, ratings) moves on its own and is not the game's.

use serde_json::{json, Value};

use super::{Kind, Parts};

fn statistics(champion: &mut Value) {
    const COUNTED: [&str; 7] = ["positions", "positionRates", "archetypes", "ratings", "scaling", "damageType", "proof"];
    if let Some(map) = champion.as_object_mut() {
        map.retain(|key, _| !COUNTED.contains(&key.as_str()));
    }
}

fn champion(parts: &Parts, id: &str) -> Option<Value> {
    let record = parts.champions.iter().find(|champion| champion.id == id)?;
    let mut record = serde_json::to_value(record).ok()?;
    statistics(&mut record);
    Some(json!([record, parts.english.champions.get(id)]))
}

fn item(parts: &Parts, id: u32) -> Option<Value> {
    let item = parts.items.iter().find(|item| item.id == id)?;
    let text = parts.english.items.get(&id);
    let effects = text.map(|text| (&text.description, &text.effects));
    Some(json!([item.gold, item.from, item.into, item.features.stats, item.features.values, effects]))
}

fn record(parts: &Parts, kind: Kind, id: &str) -> Option<Value> {
    match kind {
        Kind::Champion => champion(parts, id),
        Kind::Item => item(parts, id.parse().ok()?),
        Kind::Rune => parts.english.runes.get(&id.parse().ok()?).map(|text| json!([text.name, text.description])),
    }
}

/// False also when either database has no such record.
pub fn unmoved(before: &Parts, after: &Parts, kind: Kind, id: &str) -> bool {
    let before = record(before, kind, id);
    before.is_some() && before == record(after, kind, id)
}
