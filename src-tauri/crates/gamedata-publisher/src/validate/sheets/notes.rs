//! What the summary of a run says of the sheets: the records without one and the sheets the reading
//! marked for review. Neither holds a database by itself.

use std::collections::HashMap;

use gamedata::kit_key;
use serde_json::Value;

use super::{by_id, Database};

/// Characters of one line: a champion may have a long list of doubts.
const LINE: usize = 160;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SheetNotes {
    pub missing: Vec<String>,
    pub review: Vec<String>,
}

impl SheetNotes {
    fn add(&mut self, who: String, sheet: Option<&Value>) {
        let Some(sheet) = sheet else {
            self.missing.push(who);
            return;
        };
        let doubts = sheet.get("review").and_then(Value::as_array).into_iter().flatten();
        let why: Vec<&str> = doubts.filter_map(Value::as_str).collect();
        if !why.is_empty() {
            self.review.push(format!("{who}: {}", why.join("; ")).chars().take(LINE).collect());
        }
    }
}

fn sheet_of<'a>(sheets: &HashMap<u64, &'a Value>, id: u32) -> Option<&'a Value> {
    sheets.get(&u64::from(id)).copied()
}

pub fn notes(db: &Database) -> SheetNotes {
    let mut notes = SheetNotes::default();
    for champion in &db.champions {
        notes.add(format!("champion {}", champion.id), db.kits.get(kit_key(&champion.id)));
    }
    let [items, runes, shards, spells] = ["items", "runes", "shards", "spells"].map(|kind| by_id(&db.gear, kind));
    for item in &db.items {
        notes.add(format!("item {} ({})", item.name_en, item.id), sheet_of(&items, item.id));
    }
    for rune in db.runes.trees.iter().flat_map(|tree| tree.slots.iter().flatten()) {
        notes.add(format!("rune {} ({})", rune.name_en, rune.id), sheet_of(&runes, rune.id));
    }
    for shard in &db.runes.shards {
        notes.add(format!("shard {}", shard.id), sheet_of(&shards, shard.id));
    }
    for spell in &db.summoners {
        notes.add(format!("spell {} ({})", spell.name_en, spell.id), sheet_of(&spells, spell.id));
    }
    notes
}
