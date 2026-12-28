//! The combat sheets (kits.json and gear.json). A record without one does not hold a database;
//! too many of them do, and so does a sheet that lost much of what the published one said.

mod jumps;
mod measure;
mod notes;
mod written;

use std::collections::HashMap;

use gamedata::cdn::codes;
use gamedata::gear::Gear;
use gamedata::{kit_key, Champion, Item, Kits, GEAR_FILE, KITS_FILE};
use serde::Deserialize;
use serde_json::Value;

use super::{Database, Reasons};
use crate::limits::MAX_SHEETS_MISSING;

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
    // Asked of sheets still without their memory, which count as read by the same code.
    check(Some(published), &db, true, &mut reasons);
    !reasons.is_empty()
}

/// What jumped by our code alone holds nothing and comes back, to be told.
pub(super) fn check(
    published: Option<&Database>,
    db: &Database,
    same_reading: bool,
    reasons: &mut Reasons,
) -> Vec<String> {
    missing(db, reasons);
    let Some(published) = published else { return Vec::new() };
    let told = jumps::check(published, db, same_reading, reasons);
    items(published, db, reasons);
    told
}
