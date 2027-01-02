//! What a sheet carries, read from the sheet as it is written, so that the published one may be of
//! an older reading and a kind of mechanic added tomorrow still counts.

use std::collections::BTreeSet;

use serde_json::{json, Map, Value};

/// One thing a sheet does, with whether a plain fight counts it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Atom {
    pub what: String,
    pub counted: bool,
}

pub(super) type Atoms = BTreeSet<Atom>;

fn add(atoms: &mut Atoms, what: impl Into<String>, counted: bool) {
    atoms.insert(Atom { what: what.into(), counted });
}

fn text<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    map.get(key).and_then(Value::as_str)
}

// A formula of nothing but zeros is no number at all.
pub(super) fn zero(formula: &Value) -> bool {
    let terms = formula.get("t").and_then(Value::as_array);
    terms.is_some_and(|terms| {
        terms.iter().all(|term| {
            let figures = ["c", "l"].into_iter().filter_map(|key| term.get(key)?.as_array()).flatten();
            let mut figures = figures.filter_map(Value::as_f64).peekable();
            figures.peek().is_some() && figures.all(|figure| figure == 0.0)
        })
    })
}

fn switched(map: &Map<String, Value>, key: &str) -> bool {
    map.get(key).and_then(Value::as_bool) == Some(true)
}

// The shapes the contract repeats wherever they stand: hits, controls, bonuses and states.
fn shaped(map: &Map<String, Value>, atoms: &mut Atoms) {
    if let (Some(kind), Some(formula)) = (text(map, "kind"), map.get("formula")) {
        let conditional = text(map, "when") == Some("IfCondition") && map.get("below").is_none();
        add(atoms, format!("hit {kind}"), !conditional && !zero(formula));
        if text(map, "when") == Some("WithAlly") {
            add(atoms, "ally", true);
        }
    } else if let (Some(kind), Some(_)) = (text(map, "kind"), map.get("duration")) {
        add(atoms, format!("control {kind}"), !switched(map, "conditional"));
    } else if let (Some(kind), Some(_)) = (text(map, "kind"), map.get("seconds")) {
        add(atoms, format!("state {kind}"), true);
        // What only the near ones can hurt takes that much less: what a plain reading gave as a
        // reduction.
        if kind == "Shrouded" {
            add(atoms, "boost DamageReduction", true);
        }
    }
    if let (Some(stat), Some(amount)) = (text(map, "stat"), map.get("amount")) {
        add(atoms, format!("boost {stat}"), !switched(map, "conditional") && !zero(amount));
        if switched(map, "ally") {
            add(atoms, "ally", true);
        }
    }
}

// Lists that say something by standing there at all.
const LISTS: [(&str, &str); 4] = [("shreds", "shred"), ("refunds", "refund"), ("helps", "ally"), ("charges", "charges")];
/// The key is the name of an effect of gear (`Effect::Grant`) or of a mechanic of a champion.
const NAMED: [&str; 29] = [
    "Amplify",
    "Expose",
    "Weaken",
    "Mitigate",
    "Shred",
    "Execute",
    "Grievous",
    "Stacking",
    "Revive",
    "Cleanse",
    "Refund",
    "RefundTotal",
    "Restore",
    "RestoreEnergy",
    "Defer",
    "Redirect",
    "ShieldBreak",
    "OnHitAgain",
    "Crit",
    "Shield",
    "Overheal",
    "ExcessHealth",
    "Chain",
    "Store",
    "Convert",
    "Multiply",
    "Grant",
    "Mark",
    "ResetAttack",
];

fn object(map: &Map<String, Value>, atoms: &mut Atoms) {
    shaped(map, atoms);
    for (key, name) in LISTS {
        if map.get(key).is_some_and(|found| found.as_array().is_none_or(|list| !list.is_empty()) && !found.is_null()) {
            add(atoms, name, true);
        }
    }
    if matches!(text(map, "target"), Some("Area" | "Line" | "Cone")) {
        add(atoms, "area", true);
    }
    for (key, value) in map {
        if NAMED.contains(&key.as_str()) {
            add(atoms, format!("effect {key}"), true);
        }
        walk(value, atoms);
    }
}

/// Adds to `atoms` everything under `value`.
pub(super) fn walk(value: &Value, atoms: &mut Atoms) {
    match value {
        Value::Object(map) => object(map, atoms),
        Value::Array(list) => list.iter().for_each(|one| walk(one, atoms)),
        Value::String(name) if NAMED.contains(&name.as_str()) => add(atoms, format!("effect {name}"), true),
        _ => {}
    }
}

/// The ability with each part that depends on something as the fight has it: worth what it comes
/// to on average, and so counted.
pub(super) fn settled(ability: &Value) -> Value {
    let mut ability = ability.clone();
    let needs = ability.get("depends").and_then(Value::as_array).into_iter().flatten();
    let needs: Vec<String> = needs.filter_map(|part| part.get("what")?.as_str().map(str::to_string)).collect();
    let waits = [
        ("hits", "source", "when", json!("IfCondition"), json!("Always")),
        ("controls", "kind", "conditional", json!(true), json!(false)),
        ("boosts", "stat", "conditional", json!(true), json!(false)),
    ];
    for (list, named, field, held, there) in waits {
        for part in ability.get_mut(list).and_then(Value::as_array_mut).into_iter().flatten() {
            let needed = part.get(named).and_then(Value::as_str).is_some_and(|name| needs.iter().any(|n| n == name));
            if needed && part.get(field) == Some(&held) {
                part[field] = there.clone();
            }
        }
    }
    ability
}
