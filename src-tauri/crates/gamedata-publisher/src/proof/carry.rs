//! A round whose proof did not run goes out all the same. What the published sheets remember goes
//! with it, so that the next proof still knows what had been proven: a sheet that did not move
//! keeps its memory as it was, and one that did is marked as never checked.

use gamedata::kit_key;
use gamedata_builder::review::Draft;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{json, Value};

use super::compare::holds;
use super::review::{Kits, Studied};
use super::write::{self, GearFile};
use super::{Kind, Previous};

#[derive(Deserialize)]
struct Named {
    id: String,
}

// What `new` is remembered as; None to leave it without a memory, as the published one was.
fn memory(kind: Kind, published: Option<&Value>, new: &RawValue) -> Option<Value> {
    // A record that was never proven: whatever it lacks is still to be told.
    let Some(published) = published else { return Some(json!({ "gaps": [], "unchecked": true })) };
    let mut before = published.clone();
    let proof = before.as_object_mut()?.remove("proof");
    if serde_json::from_str::<Value>(new.get()).ok()? == before {
        return proof;
    }
    let mut proof = proof.unwrap_or_else(|| json!({}));
    // This one was not read from what the sheet before it was.
    for stale in ["record", "said"] {
        proof.as_object_mut()?.remove(stale);
    }
    proof["unchecked"] = json!(true);
    // Without a memory the next proof would take what this sheet lacks for long known.
    if proof.get("gaps").is_none() {
        proof["gaps"] = json!([]);
    }
    // The sheet this one replaces counted things the words may never name.
    proof["held"] = json!(holds(kind, published));
    Some(proof)
}

fn published<'a>(previous: &'a Previous, kind: Kind, id: &str) -> Option<&'a Value> {
    if kind == Kind::Champion {
        return previous.db.kits.get(kit_key(id));
    }
    let list = if kind == Kind::Rune { "runes" } else { "items" };
    let all = previous.db.gear.get(list).and_then(Value::as_array)?;
    all.iter().find(|sheet| sheet.get("id").and_then(Value::as_u64) == id.parse().ok())
}

fn remember(previous: &Previous, kind: Kind, id: String, sheet: &mut Box<RawValue>, studied: &mut Studied) {
    let Some(proof) = memory(kind, published(previous, kind, &id), sheet) else { return };
    *sheet = write::proved(sheet.clone(), &proof);
    if let Some(places) = proof.get("study").and_then(|places| Vec::<String>::deserialize(places).ok()) {
        studied.entry(kind).or_default().insert(id, places);
    }
}

/// Amends `draft` with what `previous` remembers, its marks of study included.
pub fn carry(previous: &Previous, draft: &mut Draft) -> serde_json::Result<()> {
    let mut kits: Kits = serde_json::from_slice(draft.kits)?;
    let mut gear: GearFile = serde_json::from_slice(draft.gear)?;
    let mut studied = Studied::new();
    for Named { id } in serde_json::from_str::<Vec<Named>>(draft.champions)? {
        if let Some(sheet) = kits.get_mut(&kit_key(&id)) {
            remember(previous, Kind::Champion, id, sheet, &mut studied);
        }
    }
    for (kind, sheets) in [(Kind::Item, &mut gear.items), (Kind::Rune, &mut gear.runes)] {
        for sheet in sheets {
            if let Some(id) = write::id(sheet) {
                remember(previous, kind, id.to_string(), sheet, &mut studied);
            }
        }
    }
    let files = [(Kind::Champion, &mut *draft.champions), (Kind::Item, &mut *draft.items), (Kind::Rune, &mut *draft.runes)];
    for (kind, file) in files {
        if let Some(targets) = studied.get(&kind) {
            write::mark(file, targets)?;
        }
    }
    (*draft.kits, *draft.gear) = (serde_json::to_vec(&kits)?, serde_json::to_vec(&gear)?);
    Ok(())
}
