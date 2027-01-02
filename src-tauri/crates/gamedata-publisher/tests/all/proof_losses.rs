//! Every hit of damage the fight counts, of every sheet of the local database, taken away one at a
//! time: the proof has to tell each loss.

use std::path::Path;

use serde_json::{Map, Value};

use crate::proof_hits::lost;
use crate::proof_world::World;

/// Where one hit stands in its sheet, as the steps down to it.
type Way = Vec<String>;

fn damage(hit: &Value) -> bool {
    matches!(hit["kind"].as_str(), Some("Physical" | "Magic" | "True")) && hit["when"] != "Total"
}

// What the fight counts of an ability: what is always there, what depends on something, what reaches
// the low or a team, and a best case where no ordinary hit is.
fn counted(ability: &Value, hit: &Value) -> bool {
    let needed = ability["depends"].as_array().into_iter().flatten().any(|part| part["what"] == hit["source"]);
    let plain = ability["hits"].as_array().into_iter().flatten().any(|one| damage(one) && one["when"] == "Always");
    let by_when = match hit["when"].as_str() {
        Some("Always" | "WithAlly" | "PerExtra") => true,
        Some("IfCondition") => !hit["below"].is_null(),
        Some("AtBest") => !plain,
        _ => false,
    };
    damage(hit) && (needed || by_when)
}

// The ways to every hit of damage anywhere under `value`.
fn under(value: &Value, way: &mut Way, found: &mut Vec<Way>) {
    if value.get("when").is_some() && damage(value) {
        found.push(way.clone());
    }
    let below: Vec<(String, &Value)> = match value {
        Value::Object(map) => map.iter().map(|(name, one)| (name.clone(), one)).collect(),
        Value::Array(list) => list.iter().enumerate().map(|(at, one)| (at.to_string(), one)).collect(),
        _ => Vec::new(),
    };
    for (step, one) in below {
        way.push(step);
        under(one, way, found);
        way.pop();
    }
}

fn hits_of(kit: &Value) -> Vec<Way> {
    let mut found = Vec::new();
    for (at, ability) in kit["abilities"].as_array().into_iter().flatten().enumerate() {
        let hits = ability["hits"].as_array().into_iter().flatten().enumerate();
        let way = |hit: usize| ["abilities", &at.to_string(), "hits", &hit.to_string()].map(String::from).to_vec();
        found.extend(hits.filter(|(_, hit)| counted(ability, hit)).map(|(hit, _)| way(hit)));
    }
    under(&kit["mechanics"], &mut vec!["mechanics".to_string()], &mut found);
    found
}

// The sheet without the hit at the end of `way`.
fn without(kit: &Value, way: &[String]) -> Value {
    let mut kit = kit.clone();
    let (last, steps) = way.split_last().unwrap();
    let list = steps.iter().fold(&mut kit, |value, step| match value {
        Value::Array(list) => &mut list[step.parse::<usize>().unwrap()],
        other => &mut other[step.as_str()],
    });
    list.as_array_mut().unwrap().remove(last.parse().unwrap());
    kit
}

// The probe wearing one champion's sheet, with no words that could speak for the loss.
fn wearing(kit: &Value) -> World {
    let mut world = World::new();
    world.items.clear();
    world.gear["items"] = Value::Array(Vec::new());
    let texts = world.english.champions.get_mut("Probe").unwrap();
    texts.passive.description.clear();
    texts.spells.iter_mut().for_each(|spell| spell.description.clear());
    world.kits["probe"] = kit.clone();
    world
}

// Made and not kept with the code, like the database the sheet guard reads.
fn sheets() -> Vec<(String, Value)> {
    let path = "resources/data/kits.json";
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(path));
    let text = text.unwrap_or_else(|why| panic!("{path} is missing ({why}): `npm run fetch-data`"));
    let kits: Map<String, Value> = serde_json::from_str(&text).unwrap();
    let plain = |(id, mut kit): (String, Value)| {
        kit.as_object_mut().unwrap().remove("proof");
        (id, kit)
    };
    kits.into_iter().map(plain).collect()
}

// How many hits these sheets hold, and those that left without a word.
fn taken_away(sheets: &[(String, Value)]) -> (usize, Vec<String>) {
    let (mut cut, mut silent) = (0, Vec::new());
    for (id, kit) in sheets {
        let published = wearing(kit);
        for way in hits_of(kit) {
            cut += 1;
            if lost(&published, &wearing(&without(kit, &way))).is_empty() {
                silent.push(format!("{id} {}", way.join(".")));
            }
        }
    }
    (cut, silent)
}

#[test]
fn every_hit_of_damage_taken_away_is_told() {
    let sheets = sheets();
    let results: Vec<(usize, Vec<String>)> = std::thread::scope(|scope| {
        let chunks = sheets.chunks(sheets.len().div_ceil(4).max(1));
        let workers: Vec<_> = chunks.map(|some| scope.spawn(move || taken_away(some))).collect();
        workers.into_iter().map(|worker| worker.join().unwrap()).collect()
    });
    let cut: usize = results.iter().map(|(cut, _)| cut).sum();
    let silent: Vec<String> = results.into_iter().flat_map(|(_, silent)| silent).collect();
    assert!(cut > sheets.len(), "only {cut} hits found in {} sheets", sheets.len());
    assert!(silent.is_empty(), "{} of {cut} hits taken away with nothing told: {silent:#?}", silent.len());
}
