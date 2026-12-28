//! The pieces a champion's sheet has beside its abilities (`gamedata::kit::Mechanic`), as the
//! proof reads them. Hits, controls, bonuses, states and refunds are read wherever they stand
//! (`atoms`); here is what only the kind of piece says: whose keys it speaks of, and what its own
//! fields do. A kind not named here fails the tests until somebody says what it does.

use serde_json::Value;

/// All these do is written in what they hold, or `delivered` knows them by name.
#[rustfmt::skip]
const WRITTEN: &[&str] = &[
    "EveryNth", "Stored", "Stacking", "Empower", "AtMaxStacks", "Primed", "Building", "CountsSooner", "Boomerang",
    "AfterCast", "Mark", "RapidFire", "Proxy", "Magazine", "Echo", "Later", "AttackIs", "OnCooldown", "WhileReady",
    "BuildsUp", "EachOnCooldown", "OnHitShare", "OnLone", "Recast", "Execute", "Reset", "Gate", "During",
    "SpendsCharges", "Charged", "ExecuteUnder", "Cleanse", "Isolates", "Shatters", "Extends", "Pierces", "Ramps",
    "Hijack", "NeedsForm", "Awakens", "Counter", "CritRule", "ChosenForm", "Milestone", "SpeedCap", "QuickerBy",
    "KeyHaste", "InForm", "Evolves", "Revive", "KeepsMore", "Lifeline", "Shrugs", "PastDeath", "CostGrows",
    "Quiets",
];

/// What these do whatever their figures, as the atoms that would show it.
const ALWAYS: &[(&str, &[&str])] = &[
    ("GivesBack", &["hit Heal"]),
    ("Drain", &["hit Heal"]),
    ("Banks", &["hit Shield", "hit Heal"]),
    ("BlocksFirst", &["state Block"]),
    ("EnemyStasis", &["state Stasis"]),
    ("Restores", &["effect Restore"]),
    ("Trophies", &["boost AttackDamage"]),
];

fn text<'a>(body: &'a Value, field: &str) -> Option<&'a str> {
    body.get(field).and_then(Value::as_str)
}

fn set(body: &Value, field: &str) -> bool {
    body.get(field).is_some_and(|found| !found.is_null())
}

fn list<'a>(body: &'a Value, field: &str) -> impl Iterator<Item = &'a Value> {
    body.get(field).and_then(Value::as_array).into_iter().flatten()
}

// A target that loses a damage reduction takes that much more.
fn exposes(body: &Value) -> bool {
    list(body, "boosts").filter_map(|boost| text(boost, "stat")).any(|stat| stat.ends_with("Reduction"))
}

// What these do goes by their figures.
fn by_figures(name: &str, body: &Value) -> Option<Vec<String>> {
    let when = |so: bool, atom: &str| so.then(|| atom.to_string()).into_iter().collect();
    Some(match name {
        "KeepsDamage" => {
            let mut all: Vec<String> = when(set(body, "healed"), "hit Heal");
            all.push("hit Shield".to_string());
            all
        }
        "Transform" => when(set(body, "attack_range"), "boost AttackRange"),
        "Weaken" => when(exposes(body), "effect Expose"),
        "Spreads" | "SwapsAttack" => when(matches!(text(body, "over"), Some("Area" | "Line" | "Cone")), "area"),
        "SplitsAttack" | "DealtAgain" => text(body, "kind").map(|kind| format!("hit {kind}")).into_iter().collect(),
        "Steal" => list(body, "stats").filter_map(Value::as_str).map(|stat| format!("boost {stat}")).collect(),
        _ => return None,
    })
}

/// What a piece does that no hit, control, bonus or state written in it shows, as the atoms that
/// would show it; None for a kind of piece the proof has not been taught.
pub(super) fn does(name: &str, body: &Value) -> Option<Vec<String>> {
    if WRITTEN.contains(&name) {
        return Some(Vec::new());
    }
    let always = ALWAYS.iter().find(|(known, _)| *known == name);
    always.map(|(_, atoms)| atoms.iter().map(|atom| atom.to_string()).collect()).or_else(|| by_figures(name, body))
}

/// Whether the proof has been taught the kind of piece called `name`.
pub fn knows_piece(name: &str) -> bool {
    does(name, &Value::Null).is_some()
}

// A figure that follows the rank of a key is that key's, whatever sets the piece off.
fn ranked(value: &Value, key: &str) -> bool {
    match value {
        Value::Object(map) => text(value, "ranks_of") == Some(key) || map.values().any(|one| ranked(one, key)),
        Value::Array(all) => all.iter().any(|one| ranked(one, key)),
        _ => false,
    }
}

fn speaks_of(name: &str, body: &Value, key: &str) -> bool {
    let named = ["slot", "reset", "by", "release"].into_iter().filter_map(|field| text(body, field));
    let mut named = named.peekable();
    let own = named.peek().is_some();
    let triggered = ["counted", "on", "applied", "spent", "per", "gained_by"].into_iter().any(|field| {
        let triggers = list(body, field).filter_map(Value::as_object);
        triggers.flat_map(|map| map.values()).any(|slot| slot.as_str() == Some(key))
    });
    // One that names no key is the passive's, and so is the one wait that all awakened keys share.
    let passive = key == "P" && (!own || name == "Awakens");
    named.any(|slot| slot == key) || triggered || passive || ranked(body, key)
}

/// The pieces of a champion's sheet that speak of `key`, each with its name.
pub(super) fn mechanics<'a>(kit: &'a Value, key: &str) -> Vec<(&'a str, &'a Value)> {
    let tagged = list(kit, "mechanics").filter_map(|one| match one {
        Value::Object(map) => map.iter().next().map(|(name, body)| (name.as_str(), body)),
        Value::String(name) => Some((name.as_str(), one)),
        _ => None,
    });
    tagged.filter(|(name, body)| speaks_of(name, body, key)).collect()
}
