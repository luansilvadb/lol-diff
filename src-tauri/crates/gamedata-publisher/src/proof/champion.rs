//! What one champion's sheet lacks, key by key.

use std::collections::{BTreeMap, BTreeSet};

use fighters::{LeftOut, Why};
use gamedata::kit::Slot;
use gamedata::kit_key;
use gamedata_kits::{promises, Promise};
use serde_json::Value;

use super::atoms::{self, Atoms};
use super::{delivered, Base, Code, Finding};

const KEYS: [(&str, Slot); 5] = [("P", Slot::P), ("Q", Slot::Q), ("W", Slot::W), ("E", Slot::E), ("R", Slot::R)];

fn text<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str)
}

fn of_key<'a>(kit: &'a Value, key: &'a str) -> impl Iterator<Item = &'a Value> {
    let all = kit.get("abilities").and_then(Value::as_array).into_iter().flatten();
    all.filter(move |ability| text(ability, "slot") == Some(key))
}

// A second cast is often written as a hit that lands twice, or as a second hit of damage.
fn several(ability: &Value) -> bool {
    let hits = || ability.get("hits").and_then(Value::as_array).into_iter().flatten();
    let twice = hits().filter_map(|hit| hit.get("count")?.as_f64()).any(|count| count > 1.0);
    let damage = |hit: &&Value| matches!(text(hit, "kind"), Some("Physical" | "Magic" | "True"));
    twice || hits().filter(damage).filter(|hit| text(hit, "when") == Some("Always")).count() > 1
}

/// Everything the sheet holds for one key: its abilities, every form of them and its mechanics.
pub(super) fn carried(kit: &Value, key: &str) -> Atoms {
    let mut found = Atoms::new();
    let mut forms = 0;
    for ability in of_key(kit, key) {
        forms += 1;
        atoms::walk(ability, &mut found);
        if several(ability) {
            found.insert(atoms::Atom { what: "several".into(), counted: true });
        }
    }
    if forms > 1 {
        found.insert(atoms::Atom { what: "form".into(), counted: true });
    }
    for (name, body) in atoms::mechanics(kit, key) {
        found.insert(atoms::Atom { what: format!("mechanic {name}"), counted: true });
        atoms::walk(body, &mut found);
    }
    found
}

// The tooltips where there are any, and the short texts every database carries.
fn words(base: &Base, id: &str, slot: Slot) -> String {
    let full = base.words.get(&kit_key(id)).into_iter().flatten().filter(|said| said.slot == slot);
    let mut all: Vec<String> = full.map(|said| said.words.clone()).collect();
    if let Some(texts) = base.parts.english.champions.get(id) {
        let short = match slot {
            Slot::P => Some(&texts.passive.description),
            Slot::Q => texts.spells.first().map(|spell| &spell.description),
            Slot::W => texts.spells.get(1).map(|spell| &spell.description),
            Slot::E => texts.spells.get(2).map(|spell| &spell.description),
            Slot::R => texts.spells.get(3).map(|spell| &spell.description),
        };
        all.extend(short.cloned());
    }
    all.join("<br><br>")
}

fn short(sentence: &str) -> String {
    sentence.chars().take(90).collect()
}

// The words against the sheet, one promise at a time.
fn promised(key: &str, said: &[(Promise, String)], atoms: &Atoms, out: &mut Vec<Finding>) {
    for (promise, sentence) in said {
        let Some(present) = delivered::broken(*promise, atoms) else { continue };
        let name = delivered::name(*promise);
        let (code, what) = if present {
            (Code::Uncounted, format!("{name}: only behind a condition the fight does not count"))
        } else {
            (Code::Missing, format!("{name}: not in the sheet (\"{}\")", short(sentence)))
        };
        let finding = Finding::new(code, key, what);
        out.push(if present { finding } else { finding.weighed(delivered::telling(*promise)) });
    }
}

// What the reading itself gave up on, key by key.
fn unread(kit: &Value, key: &str, out: &mut Vec<Finding>) {
    let notes = of_key(kit, key).flat_map(|a| a.get("unresolved").and_then(Value::as_array).into_iter().flatten());
    for note in notes {
        let part = |field| text(note, field).unwrap_or_default();
        // A wait the game does not list and a throw it does not time say little of the fight.
        let what = part("what");
        let weak = what == "cooldown" || what.starts_with("control ");
        out.push(Finding::new(Code::Unread, key, format!("{what}: {}", part("why"))).weighed(!weak));
    }
}

fn key_of(left: &LeftOut) -> &str {
    if left.from == "passive" {
        "P"
    } else {
        &left.from
    }
}

fn left_out(base: &Base, id: &str) -> BTreeMap<String, Vec<Finding>> {
    let mut all: BTreeMap<String, Vec<Finding>> = BTreeMap::new();
    let Some(fighter) = base.fighter(id) else { return all };
    // What the reading gave up on is told from the sheet itself, and a team is there for allies.
    let missing = |why: Why| why.is_missing() && !matches!(why, Why::Unresolved | Why::NoAlly);
    for left in fighter.left_out().iter().filter(|left| missing(left.why)) {
        let key = key_of(left).to_string();
        let what = format!("{}: left out of the fight ({:?})", left.what, left.why);
        all.entry(key.clone()).or_default().push(Finding::new(Code::LeftOut, key, what));
    }
    all
}

/// Every finding of one champion; a champion without a sheet lacks everything.
pub fn champion(base: &Base, id: &str) -> Vec<Finding> {
    let Some(kit) = base.kit(id) else {
        return vec![Finding::new(Code::Vanished, "all", "no combat sheet")];
    };
    let mut left = left_out(base, id);
    let mut out = Vec::new();
    for (key, slot) in KEYS {
        let atoms = carried(kit, key);
        let said = promises(&words(base, id, slot));
        let before = out.len();
        promised(key, &said, &atoms, &mut out);
        unread(kit, key, &mut out);
        out.extend(left.remove(key).unwrap_or_default());
        let nothing = atoms.is_empty() && out.len() == before;
        if nothing && (of_key(kit, key).next().is_none() || key != "P") {
            out.push(Finding::new(Code::Vanished, key, "nothing in the sheet speaks of it and nothing says why"));
        }
    }
    let unique: BTreeSet<Finding> = out.into_iter().collect();
    unique.into_iter().collect()
}
