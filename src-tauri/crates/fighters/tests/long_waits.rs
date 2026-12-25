//! Everything on a sheet that takes more than 20 s to come back waits that long in the fighter: a
//! fight counts it by the chance of finding it ready, so a wait that got lost would make it free.
//!
//! `cargo test -p fighters --test long_waits -- --nocapture` lists them all.

mod common;

use std::sync::Mutex;

use common::{each, read_kits, sheets};
use fighters::{prepare, Person, Sheets, Why};
use gamedata::gear::{Gear, ItemSheet, RuneSheet, SpellSheet};
use gamedata::kit::Kit;
use gamedata::Champion;
use serde_json::Value;

const LONG: f64 = 20.0;
/// An owner for each way of fighting, so that whatever sets a thing off happens to somebody.
const OWNERS: [&str; 7] = ["Leona", "Jinx", "Lux", "Lulu", "Darius", "Zed", "Soraka"];

/// The largest plain number of a wait, a list by rank or a formula.
fn longest(wait: &Value) -> f64 {
    match wait {
        Value::Number(number) => number.as_f64().unwrap_or(0.0),
        Value::Array(list) => list.iter().map(longest).fold(0.0, f64::max),
        Value::Object(formula) => formula.get("t").and_then(Value::as_array).map_or(0.0, |terms| {
            let part = |term: &Value, key: &str| term.get(key).map(longest).filter(|most| *most > 0.0).unwrap_or(1.0);
            terms.iter().map(|term| part(term, "c") * part(term, "l")).sum()
        }),
        _ => 0.0,
    }
}

/// Every number of a wait three times as long.
fn stretch(wait: &mut Value) {
    match wait {
        Value::Array(list) => list.iter_mut().for_each(stretch),
        Value::Object(formula) => {
            let terms = formula.get_mut("t").and_then(Value::as_array_mut);
            terms.into_iter().flatten().filter_map(|term| term.get_mut("c")).for_each(stretch);
        }
        Value::Number(number) => *wait = Value::from(number.as_f64().unwrap_or(0.0) * 3.0),
        _ => {}
    }
}

/// Where the long waits of a sheet are, as paths into it.
fn long_waits(sheet: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = vec![(String::new(), sheet)];
    while let Some((path, value)) = open.pop() {
        match value {
            Value::Object(fields) => {
                for (key, inner) in fields {
                    let at = format!("{path}/{key}");
                    if key == "cooldown" && longest(inner) > LONG {
                        out.push(at);
                    } else {
                        open.push((at, inner));
                    }
                }
            }
            Value::Array(list) => open.extend(list.iter().enumerate().map(|(n, one)| (format!("{path}/{n}"), one))),
            _ => {}
        }
    }
    out.sort();
    out
}

/// The sheet with one of its waits stretched, and how long that wait was.
fn stretched<T: serde::Serialize + serde::de::DeserializeOwned>(sheet: &T, path: &str) -> (T, f64) {
    let mut value = serde_json::to_value(sheet).expect("a sheet is data");
    let wait = value.pointer_mut(path).expect("the path was just found");
    let was = longest(wait);
    stretch(wait);
    (serde_json::from_value(value).expect("the same shape"), was)
}

fn made(sheets: &Sheets, who: &Person, items: &[(u32, f64)]) -> String {
    prepare(sheets, who).map(|prepared| format!("{:?}", prepared.with(items))).unwrap_or_default()
}

fn late(champion: &str, alone: bool) -> Person {
    Person { champion: champion.into(), level: 18, minute: 35.0, alone, ..Default::default() }
}

/// What a sheet has with a long wait and the fighter does not hear of, after listing them all.
fn unheard(all: Vec<(String, f64, bool)>) -> Vec<String> {
    let mut all = all;
    all.sort_by(|a, b| a.0.cmp(&b.0));
    for (what, wait, heard) in &all {
        println!("{} {wait:>5.0} s  {what}", if *heard { "ok " } else { "NO " });
    }
    all.into_iter().filter(|(_, _, heard)| !heard).map(|(what, wait, _)| format!("{what}: {wait} s")).collect()
}

#[test]
fn of_champions() {
    let (champions, kits) = read_kits();
    let found = Mutex::new(Vec::new());
    each(&champions, |champion: &Champion| {
        let Some(kit) = kits.get(&gamedata::kit_key(&champion.id)) else { return };
        let build = |kit: &Kit, alone: bool| {
            let kits = [(gamedata::kit_key(&champion.id), kit.clone())].into_iter().collect();
            let sheets = Sheets::new(std::slice::from_ref(champion), kits, Gear::default());
            // The ranks are said, or the order they are taken in would follow the wait.
            made(&sheets, &Person { ranks: Some([5, 5, 5, 3]), ..late(&champion.id, alone) }, &[])
        };
        let value = serde_json::to_value(kit).expect("a sheet is data");
        for path in long_waits(&value) {
            let (other, wait) = stretched(kit, &path);
            let heard = [true, false].into_iter().any(|alone| build(kit, alone) != build(&other, alone));
            let heard = heard || no_use(champion, kit, &path);
            let owner = path.rsplit_once('/').map_or("", |(owner, _)| owner);
            let name = value.pointer(&format!("{owner}/spell")).and_then(Value::as_str).unwrap_or(owner);
            found.lock().expect("no check panicked").push((format!("{}: {name}", champion.id), wait, heard));
        }
    });
    let lost = unheard(found.into_inner().expect("no check panicked"));
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

/// A key told to do nothing a fight can use, or left in a form that is not fought in; or a mechanic
/// told to have no figures.
fn no_use(champion: &Champion, kit: &Kit, path: &str) -> bool {
    if let Some(mechanic) = path.strip_prefix("/mechanics/").and_then(|rest| rest.split('/').nth(1)) {
        let left = prepare(sheets(), &late(&champion.id, false)).map(|p| p.left_out().to_vec()).unwrap_or_default();
        return left.iter().any(|left| left.why == Why::NoWord && left.what.contains(mechanic));
    }
    let place = path.strip_prefix("/abilities/").and_then(|rest| rest.split('/').next()?.parse::<usize>().ok());
    let Some(ability) = place.and_then(|n| kit.abilities.get(n)) else { return false };
    let Some(prepared) = prepare(sheets(), &late(&champion.id, false)) else { return false };
    let key = format!("{:?}", ability.slot);
    let told = |what: &str| prepared.left_out().iter().any(|left| left.from == key && left.what.contains(what));
    told("nothing a fight can use") || ability.form.as_ref().is_some_and(|form| told(&format!("in form {form}")))
}

/// Whether some owner fights differently when the wait is longer.
fn heard_by_someone(gear: impl Fn(bool) -> Gear, who: impl Fn(Person) -> Person, items: &[(u32, f64)]) -> bool {
    let (champions, kits) = read_kits();
    let [before, after] = [false, true].map(|longer| Sheets::new(&champions, kits.clone(), gear(longer)));
    OWNERS.into_iter().flat_map(|owner| [(owner, false), (owner, true)]).any(|(owner, alone)| {
        let person = who(late(owner, alone));
        made(&before, &person, items) != made(&after, &person, items)
    })
}

#[test]
fn of_items_runes_and_spells() {
    let mut all: Vec<(String, f64, bool)> = Vec::new();
    let gear: Gear = common::read_gear();
    let paths = |value: Value| long_waits(&value);
    for item in &gear.items {
        for path in paths(serde_json::to_value(item).expect("a sheet is data")) {
            let (other, wait): (ItemSheet, f64) = stretched(item, &path);
            let with = |longer: bool| Gear {
                items: vec![if longer { other.clone() } else { item.clone() }],
                ..Default::default()
            };
            // A piece that needs what nobody can promise is told and left.
            let place = path.strip_prefix("/pieces/").and_then(|rest| rest.split('/').next()?.parse::<usize>().ok());
            let named = place.and_then(|n| item.pieces.get(n)).map(|piece| piece.name.clone());
            let left = prepare(sheets(), &late("Lux", false)).expect("a sheet").item_left_out(item.id);
            let told = |name: &String| {
                left.iter().any(|l| l.why == Why::Conditional && format!("{} {}", l.from, l.what).contains(name))
            };
            let heard = heard_by_someone(with, |person| person, &[(item.id, 0.0)]) || named.as_ref().is_some_and(told);
            all.push((format!("{} {path}", item.name), wait, heard));
        }
    }
    for rune in &gear.runes {
        for path in paths(serde_json::to_value(rune).expect("a sheet is data")) {
            let (other, wait): (RuneSheet, f64) = stretched(rune, &path);
            let with = |longer: bool| Gear {
                runes: vec![if longer { other.clone() } else { rune.clone() }],
                ..Default::default()
            };
            let heard = heard_by_someone(with, |person| Person { runes: vec![rune.id], ..person }, &[]);
            all.push((format!("{} {path}", rune.name), wait, heard));
        }
    }
    for spell in &gear.spells {
        for path in paths(serde_json::to_value(spell).expect("a sheet is data")) {
            let (other, wait): (SpellSheet, f64) = stretched(spell, &path);
            let with = |longer: bool| Gear {
                spells: vec![if longer { other.clone() } else { spell.clone() }],
                ..Default::default()
            };
            // Teleport and the like do nothing once the fight is on.
            let heard = spell.pieces.is_empty()
                || heard_by_someone(with, |person| Person { spells: vec![spell.id], ..person }, &[]);
            all.push((format!("{} {path}", spell.name), wait, heard));
        }
    }
    let lost = unheard(all);
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}
