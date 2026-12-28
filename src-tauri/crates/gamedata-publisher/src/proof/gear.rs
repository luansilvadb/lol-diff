//! What the sheet of an item or of a rune lacks, effect by effect.

use std::collections::{BTreeMap, BTreeSet};

use fighters::Why;
use gamedata_kits::promises;
use serde_json::Value;

use super::aside::{self, Reach};
use super::atoms::{self, Atom, Atoms};
use super::{claims, delivered, doubts, wording, Base, Code, Finding, Kind};

/// The parts of a sheet of gear that carry effects, each entry with the effect's name.
const PARTS: [&str; 3] = ["pieces", "growth", "utility"];

fn list<'a>(sheet: &'a Value, part: &str) -> impl Iterator<Item = &'a Value> {
    sheet.get(part).and_then(Value::as_array).into_iter().flatten()
}

fn name<'a>(entry: &'a Value, field: &str) -> &'a str {
    entry.get(field).and_then(Value::as_str).unwrap_or_default()
}

/// What the sheet holds, effect by effect.
pub(super) fn carried(sheet: &Value) -> BTreeMap<String, Atoms> {
    let mut all: BTreeMap<String, Atoms> = BTreeMap::new();
    for part in PARTS {
        for entry in list(sheet, part) {
            let atoms = all.entry(name(entry, "name").to_string()).or_default();
            atoms::walk(entry, atoms);
            if part != "pieces" {
                let kind = entry.get("kind").and_then(Value::as_str).unwrap_or_default();
                atoms.insert(Atom { what: format!("{part} {kind}"), counted: true });
            }
        }
    }
    all
}

/// What the reading gave up on, effect by effect, with why.
pub(super) fn unread(sheet: &Value) -> impl Iterator<Item = (&str, &str)> {
    list(sheet, "unresolved").map(|note| (name(note, "what"), name(note, "why")))
}

// Sheets name an effect as the words do, or by part of that name.
pub(super) fn alike(one: &str, other: &str) -> bool {
    let (one, other) = (one.to_lowercase(), other.to_lowercase());
    !one.is_empty() && !other.is_empty() && (one.contains(&other) || other.contains(&one))
}

// Whether the sheet speaks of the effect at all.
fn spoken(sheet: &Value, effect: &str) -> bool {
    let names = PARTS.into_iter().flat_map(|part| list(sheet, part).map(|entry| name(entry, "name")));
    let mut names = names.chain(unread(sheet).map(|(what, _)| what));
    names.any(|known| alike(effect, known))
}

/// Whether the official words of this record still name the effect.
pub(super) fn named(base: &Base, kind: Kind, id: &str, effect: &str) -> bool {
    let id = id.parse().unwrap_or_default();
    effects(base, kind, id).iter().any(|(known, _)| alike(known, effect))
}

/// The official words of one effect of this record; empty when they name it no more.
pub(super) fn said(base: &Base, kind: Kind, id: &str, effect: &str) -> String {
    let id = id.parse().unwrap_or_default();
    let named = effects(base, kind, id).into_iter().filter(|(known, _)| alike(known, effect));
    named.map(|(_, text)| text).collect::<Vec<_>>().join("<br>")
}

/// The effects the official words name, each with its text.
fn effects(base: &Base, kind: Kind, id: u32) -> Vec<(String, String)> {
    let english = base.parts.english;
    if kind == Kind::Rune {
        let rune = english.runes.get(&id);
        return rune.and_then(|r| Some((r.name.clone(), r.description.clone()?))).into_iter().collect();
    }
    let effects = english.items.get(&id).and_then(|item| item.effects.as_ref()).into_iter().flatten();
    effects.map(|effect| (effect.name.clone(), effect.text.clone())).collect()
}

fn promised(effects: &[(String, String)], sheet: &Value, out: &mut Vec<Finding>) {
    let held = carried(sheet);
    for (effect, text) in effects {
        let atoms = claims::of_effect(effects, &held, effect);
        for (promise, _) in promises(text) {
            let Some(present) = delivered::broken(promise, &atoms) else { continue };
            let reach = aside::reach(promise, &atoms, text);
            if reach == Reach::Elsewhere || wording::answers(promise, &atoms, text) {
                continue;
            }
            let what = delivered::name(promise);
            let (code, what) = if present {
                (Code::Uncounted, format!("{what}: only behind a condition the fight does not count"))
            } else {
                (Code::Missing, format!("{what}: not in the sheet"))
            };
            let finding = Finding::new(code, effect, what);
            let finding = if present { finding } else { finding.weighed(delivered::telling(promise)) };
            out.push(if reach == Reach::Unclear { finding.weighed(false) } else { finding });
        }
    }
}

fn gear(base: &Base, kind: Kind, id: u32) -> Vec<Finding> {
    let Some(sheet) = base.sheet(kind, id) else {
        return vec![Finding::new(Code::Vanished, "all", "no combat sheet")];
    };
    let effects = effects(base, kind, id);
    let mut out = Vec::new();
    for (effect, _) in effects.iter().filter(|(effect, _)| !spoken(sheet, effect)) {
        out.push(Finding::new(Code::Vanished, effect, "nothing in the sheet speaks of it and nothing says why"));
    }
    promised(&effects, sheet, &mut out);
    out.extend(unread(sheet).map(|(what, why)| Finding::new(Code::Unread, what, why)));
    out.extend(doubts::lines(sheet).map(|line| {
        let (at, what) = line.split_once(": ").unwrap_or(("all", line));
        doubts::finding(at, what)
    }));
    if kind == Kind::Item {
        let missing = |why: Why| why.is_missing() && !matches!(why, Why::Unresolved | Why::NoAlly);
        let left = base.item_left_out(id).into_iter().filter(|left| missing(left.why));
        out.extend(left.map(|left| {
            let what = format!("{}: left out of the fight ({:?})", left.what, left.why);
            Finding::new(Code::LeftOut, left.from, what)
        }));
    }
    let unique: BTreeSet<Finding> = out.into_iter().collect();
    unique.into_iter().collect()
}

pub fn item(base: &Base, id: u32) -> Vec<Finding> {
    gear(base, Kind::Item, id)
}

pub fn rune(base: &Base, id: u32) -> Vec<Finding> {
    gear(base, Kind::Rune, id)
}
