//! What one champion's sheet lacks, key by key.

use std::collections::{BTreeMap, BTreeSet};

use fighters::{LeftOut, Why};
use gamedata::kit::Slot;
use gamedata_kits::{promises, Promise};
use serde_json::Value;

use super::atoms::{self, Atom, Atoms};
use super::elsewhere::Asked;
use super::{blows, claims, delivered, doubts, elsewhere, pieces, Base, Code, Finding};

pub(super) const KEYS: [(&str, Slot); 5] =
    [("P", Slot::P), ("Q", Slot::Q), ("W", Slot::W), ("E", Slot::E), ("R", Slot::R)];

fn text<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str)
}

pub(super) fn of_key<'a>(kit: &'a Value, key: &'a str) -> impl Iterator<Item = &'a Value> {
    let all = kit.get("abilities").and_then(Value::as_array).into_iter().flatten();
    all.filter(move |ability| text(ability, "slot") == Some(key))
}

// The abilities `wanted` of one key and its mechanics, which name no form.
fn gathered(kit: &Value, key: &str, wanted: impl Fn(&Value) -> bool) -> Atoms {
    let mut found = Atoms::new();
    let abilities: Vec<&Value> = of_key(kit, key).filter(|ability| wanted(ability)).collect();
    for ability in &abilities {
        atoms::walk(&atoms::settled(ability), &mut found);
    }
    let pieces = pieces::mechanics(kit, key);
    found.extend(blows::told(key, &abilities, &pieces).into_iter().map(|what| Atom { what, counted: true }));
    if of_key(kit, key).count() > 1 {
        found.insert(Atom { what: "form".into(), counted: true });
    }
    for (name, body) in pieces {
        found.insert(Atom { what: format!("mechanic {name}"), counted: true });
        atoms::walk(body, &mut found);
        let told = pieces::does(name, body).into_iter().flatten();
        found.extend(told.map(|what| Atom { what, counted: true }));
    }
    found
}

/// Everything the sheet holds for one key: its abilities, every form of them and its mechanics.
pub(super) fn carried(kit: &Value, key: &str) -> Atoms {
    gathered(kit, key, |_| true)
}

fn short(sentence: &str) -> String {
    sentence.chars().take(90).collect()
}

// The words against the sheet, one promise at a time; `of` names the form they speak of, and what
// only one of the `others` keeps is left in doubt.
fn promised(asked: &Asked, of: &str, words: &str, atoms: &Atoms, others: &[Atoms], out: &mut Vec<Finding>) {
    let lacking = promises(words).into_iter().filter_map(|(promise, sentence)| {
        delivered::broken(promise, atoms).map(|present| (promise, sentence, present))
    });
    let past = elsewhere::past_takedown(asked, words).map(|sentence| (Promise::Refund, sentence, false));
    for (promise, sentence, present) in lacking.chain(past) {
        if elsewhere::answers(asked, promise, &sentence, atoms) {
            continue;
        }
        let name = delivered::name(promise);
        let (code, what) = if present {
            (Code::Uncounted, format!("{name}: only behind a condition the fight does not count{of}"))
        } else {
            (Code::Missing, format!("{name}: not in the sheet{of} (\"{}\")", short(&sentence)))
        };
        let finding = Finding::new(code, asked.key, what);
        let finding = if present { finding } else { finding.weighed(delivered::telling(promise)) };
        let doubt = others.iter().any(|other| delivered::broken(promise, other).is_none());
        out.push(if doubt { finding.weighed(false) } else { finding });
    }
}

// What `Empower` plays as the other form: the conditional hits of the default entry, and no more.
// None where the key has no such piece.
fn empowered(kit: &Value, key: &str) -> Option<Atoms> {
    pieces::mechanics(kit, key).iter().find(|(name, _)| *name == "Empower")?;
    let default = of_key(kit, key).filter(|ability| text(ability, "form").is_none());
    let hits = default.flat_map(|ability| ability.get("hits").and_then(Value::as_array).into_iter().flatten());
    let mut found = Atoms::new();
    for mut hit in hits.filter(|hit| text(hit, "when") == Some("IfCondition")).cloned() {
        hit["when"] = "Always".into();
        atoms::walk(&hit, &mut found);
    }
    Some(found)
}

// The words of one key, each part of them against the sheet of whom it speaks of.
fn spoken(base: &Base, id: &str, slot: Slot, kit: &Value, key: &str, atoms: &Atoms, out: &mut Vec<Finding>) {
    let asked = |form| Asked { base, id, kit, key, form };
    let said = claims::words(base, id, slot, kit, key);
    for (form, words) in &said {
        // The short text speaks of the key as a whole.
        let Some(form) = *form else {
            promised(&asked(None), "", words, atoms, &[], out);
            continue;
        };
        for stretch in claims::stretches(&said, kit, key, form, words) {
            let sheet = |form: Option<&str>| gathered(kit, key, |ability| text(ability, "form") == form);
            let of = stretch.of.map(|name| format!(" of the {name} form")).unwrap_or_default();
            // Where the text parts the forms, what one lacks another one's pieces do not excuse.
            let mut others: Vec<Atoms> = stretch.maybe.iter().map(|one| sheet(Some(one))).collect();
            let inside = form.is_none() && stretch.of.is_some();
            others.extend(inside.then(|| empowered(kit, key)).flatten());
            promised(&asked(stretch.of), &of, &stretch.words, &sheet(stretch.of), &others, out);
        }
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

fn left_out(base: &Base, id: &str, kit: &Value) -> BTreeMap<String, Vec<Finding>> {
    let mut all: BTreeMap<String, Vec<Finding>> = BTreeMap::new();
    let Some(fighter) = base.fighter(id) else { return all };
    // What the reading gave up on is told from the sheet itself, and a team is there for allies.
    let missing = |why: Why| why.is_missing() && !matches!(why, Why::Unresolved | Why::NoAlly);
    // What only this build leaves aside, another one fights: no gap of the sheet's.
    for left in fighter.left_out().iter().filter(|left| missing(left.why) && !left.other_build) {
        let key = key_of(left).to_string();
        let what = format!("{}: left out of the fight ({:?})", left.what, left.why);
        let answered = left.why == Why::Conditional && elsewhere::counted_beside(kit, &key, &left.what);
        all.entry(key.clone()).or_default().push(Finding::new(Code::LeftOut, key, what).weighed(!answered));
    }
    all
}

// The sheet's own doubts, each at the key it begins with ("Q", "E/SpiderE").
fn doubted(kit: &Value, out: &mut Vec<Finding>) {
    for line in doubts::lines(kit) {
        let (head, rest) = line.split_once(": ").unwrap_or_default();
        let (key, form) = head.split_once('/').map_or((head, None), |(key, form)| (key, Some(form)));
        let (at, what) = if KEYS.iter().any(|(known, _)| *known == key) {
            (key, form.map_or_else(|| rest.to_string(), |form| format!("{form}: {rest}")))
        } else {
            ("all", line.to_string())
        };
        // What the reading gave up on is repeated among them, and is already told as such.
        if !out.iter().any(|told| told.code == Code::Unread && told.at == at && told.what == rest) {
            out.push(doubts::finding(at, what));
        }
    }
}

/// Every finding of one champion; a champion without a sheet lacks everything.
pub fn champion(base: &Base, id: &str) -> Vec<Finding> {
    let Some(kit) = base.kit(id) else {
        return vec![Finding::new(Code::Vanished, "all", "no combat sheet")];
    };
    let mut left = left_out(base, id, kit);
    let mut out = Vec::new();
    for (key, slot) in KEYS {
        let atoms = carried(kit, key);
        let before = out.len();
        spoken(base, id, slot, kit, key, &atoms, &mut out);
        unread(kit, key, &mut out);
        out.extend(left.remove(key).unwrap_or_default());
        let nothing = atoms.is_empty() && out.len() == before;
        if nothing && (of_key(kit, key).next().is_none() || key != "P") {
            out.push(Finding::new(Code::Vanished, key, "nothing in the sheet speaks of it and nothing says why"));
        }
    }
    doubted(kit, &mut out);
    let unique: BTreeSet<Finding> = out.into_iter().collect();
    unique.into_iter().collect()
}
