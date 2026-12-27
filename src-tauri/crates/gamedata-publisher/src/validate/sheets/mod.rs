//! The combat sheets (kits.json and gear.json). A record without one does not hold a database;
//! too many of them do, and so does a sheet that lost much of what the published one said.

mod measure;
mod notes;

use std::collections::HashMap;

use gamedata::cdn::codes;
use gamedata::gear::Gear;
use gamedata::{kit_key, Champion, Item, Kits, GEAR_FILE, KITS_FILE};
use serde::Deserialize;
use serde_json::Value;

use super::{Database, Reasons};
use crate::limits::{MAX_SHEETS_MISSING, MAX_SHEET_RATIO};

pub use notes::{notes, SheetNotes};

fn kit<'a>(db: &'a Database, champion: &str) -> Option<&'a Value> {
    db.kits.get(kit_key(champion))
}

/// The sheets of one kind of gear.json ("items", "runes"...), by id.
fn by_id<'a>(gear: &'a Value, kind: &str) -> HashMap<u64, &'a Value> {
    let sheets = gear.get(kind).and_then(Value::as_array).into_iter().flatten();
    sheets.filter_map(|sheet| Some((sheet.get("id")?.as_u64()?, sheet))).collect()
}

/// The candidate's sheets read with the types the app reads them with.
pub(super) fn readable(db: &Database, reasons: &mut Reasons) {
    if let Err(e) = Kits::deserialize(&db.kits) {
        reasons.add(codes::UNREADABLE, KITS_FILE, format!("{KITS_FILE}: {e}"));
    }
    if let Err(e) = Gear::deserialize(&db.gear) {
        reasons.add(codes::UNREADABLE, GEAR_FILE, format!("{GEAR_FILE}: {e}"));
    }
}

// Those without a sheet, when they are more than usual.
fn too_many(kind: &str, missing: Vec<String>, all: usize, reasons: &mut Reasons) {
    if missing.len() as f64 > all as f64 * MAX_SHEETS_MISSING {
        for who in missing {
            let subject = format!("{kind} {who}");
            reasons.add(codes::SHEETS_MISSING, &subject, format!("{subject} has no sheet"));
        }
    }
}

fn missing(db: &Database, reasons: &mut Reasons) {
    let champions = db.champions.iter().filter(|c| kit(db, &c.id).is_none()).map(|c| c.id.clone());
    too_many("champion", champions.collect(), db.champions.len(), reasons);
    let sheets = by_id(&db.gear, "items");
    let items = db.items.iter().filter(|i| !sheets.contains_key(&u64::from(i.id))).map(|i| i.id.to_string());
    too_many("item", items.collect(), db.items.len(), reasons);
}

// From nothing there is no ratio: an ability that gains numbers was read better than before.
fn jumped(from: f64, to: f64) -> bool {
    from > 0.0 && (to > from * MAX_SHEET_RATIO || to < from / MAX_SHEET_RATIO)
}

// A champion without a sheet is for `missing`: here both have one, and they are told apart.
fn champions(published: &Database, db: &Database, reasons: &mut Reasons) {
    for champion in &db.champions {
        let id = &champion.id;
        let (Some(before), Some(after)) = (kit(published, id), kit(db, id)) else { continue };
        if measure::deals_damage(before) && !measure::deals_damage(after) {
            let case = format!("{id} dealt damage and now deals none");
            reasons.add(codes::DAMAGE_LOST, format!("champion {id}"), case);
            continue;
        }
        let now = measure::abilities(after);
        for (ability, was) in measure::abilities(before) {
            let is = now.get(&ability).copied().unwrap_or_default();
            if jumped(was.hits, is.hits) || jumped(was.damage, is.damage) {
                let case = format!("{id} {ability}: {was} -> {is}");
                reasons.add(codes::SHEET_JUMP, format!("champion {id} {ability}"), case);
            }
        }
    }
}

fn pieces(sheet: &Value) -> usize {
    sheet.get("pieces").and_then(Value::as_array).map_or(0, Vec::len)
}

fn items(published: &Database, db: &Database, reasons: &mut Reasons) {
    let (before, after) = (by_id(&published.gear, "items"), by_id(&db.gear, "items"));
    for item in &db.items {
        let id = u64::from(item.id);
        let (Some(was), Some(is)) = (before.get(&id), after.get(&id)) else { continue };
        let legendary = was.get("category").and_then(Value::as_str) == Some("Legendary");
        if legendary && pieces(was) > 0 && pieces(is) == 0 {
            let case = format!("{} ({id}) lost its effects", item.name_en);
            reasons.add(codes::PIECES_LOST, format!("item {id}"), case);
        }
    }
}

/// Whether these sheets, as they are, would hold the data: a rule that does is not to be talked
/// round by putting published sheets back into what it looks at.
pub(crate) fn would_hold(published: &Database, champions: &[Champion], items: &[Item], kits: &Value, gear: &Value) -> bool {
    let db = Database {
        meta: published.meta.clone(),
        champions: champions.to_vec(),
        items: items.to_vec(),
        runes: published.runes.clone(),
        summoners: Vec::new(),
        texts: Vec::new(),
        kits: kits.clone(),
        gear: gear.clone(),
        typical: Value::Null,
    };
    let mut reasons = Reasons::default();
    check(Some(published), &db, &mut reasons);
    !reasons.is_empty()
}

pub(super) fn check(published: Option<&Database>, db: &Database, reasons: &mut Reasons) {
    missing(db, reasons);
    if let Some(published) = published {
        champions(published, db, reasons);
        items(published, db, reasons);
    }
}
