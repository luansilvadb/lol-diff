//! The sheet of every champion of the published database, guarded against itself: damage of it
//! read as zero, or far off, holds the data, and the same sheet says nothing.

use std::path::Path;

use gamedata::cdn::codes;
use gamedata_publisher::validate::{Database, Verdict};
use serde_json::{json, Map, Value};

use super::common::Sample;

// Made and not kept with the code: a test that lacks it fails, or it would have proven nothing.
fn published_kits() -> Map<String, Value> {
    let path = "resources/data/kits.json";
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(path));
    let text = text.unwrap_or_else(|why| panic!("{path} is missing ({why}). Make it at the root of the project: `npm run fetch-data`"));
    serde_json::from_str(&text).unwrap_or_else(|why| panic!("{path}: {why}"))
}

// Every number of every formula of whatever deals damage under `part`, so many times as much. It goes
// by the kind alone, whatever the formula is called: not by the guard's reading, or it would miss what
// the guard misses.
fn scale(part: &mut Value, by: f64) {
    // It only turns part of an attack into another kind: there is no damage of its own to change.
    if part.get("SplitsAttack").is_some() {
        return;
    }
    let times = |list: &mut Value| {
        for number in list.as_array_mut().into_iter().flatten() {
            *number = json!(number.as_f64().unwrap() * by);
        }
    };
    if matches!(part["kind"].as_str(), Some("Physical" | "Magic" | "True")) {
        for field in part.as_object_mut().into_iter().flat_map(Map::values_mut) {
            for (name, list) in field.as_object_mut().into_iter().flatten() {
                match name.as_str() {
                    "t" => list.as_array_mut().into_iter().flatten().for_each(|term| times(&mut term["c"])),
                    "min" | "max" => times(list),
                    _ => {}
                }
            }
        }
    }
    match part {
        Value::Object(map) => map.values_mut().for_each(|under| scale(under, by)),
        Value::Array(list) => list.iter_mut().for_each(|under| scale(under, by)),
        _ => {}
    }
}

fn name(ability: &Value) -> String {
    [ability["slot"].as_str(), ability["form"].as_str()].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn key_of(piece: &Value) -> &str {
    piece.as_object().into_iter().flatten().find_map(|(_, body)| body["slot"].as_str()).unwrap_or("P")
}

/// Which parts of a sheet a case changes.
#[derive(Clone, Copy, Debug)]
enum Part<'a> {
    Hits(&'a str),
    Ability(&'a str),
    Mechanics,
    All,
}

fn changed(sheet: &Value, part: Part, by: f64) -> Value {
    let mut sheet = sheet.clone();
    for ability in sheet["abilities"].as_array_mut().unwrap() {
        let chosen = match part {
            Part::Hits(key) | Part::Ability(key) => name(ability) == key,
            Part::Mechanics => false,
            Part::All => true,
        };
        if chosen {
            scale(ability, by);
        }
    }
    for piece in sheet.get_mut("mechanics").and_then(Value::as_array_mut).into_iter().flatten() {
        let chosen = match part {
            Part::Ability(key) => key_of(piece) == key,
            Part::Hits(_) => false,
            Part::Mechanics | Part::All => true,
        };
        if chosen {
            scale(piece, by);
        }
    }
    sheet
}

struct Guard {
    sample: Sample,
    published: Database,
    candidate: Database,
}

impl Guard {
    // A database of one champion, so that each case is judged by itself.
    fn of(&mut self, key: &str, sheet: &Value) {
        for db in [&mut self.published, &mut self.candidate] {
            db.champions[0].id = key.to_string();
            db.kits = json!({ key: sheet });
        }
    }

    // With the game's data for the champion moved, or as it was.
    fn judge(&mut self, key: &str, mut sheet: Value, moved: bool) -> Verdict {
        if moved {
            sheet["proof"]["record"] = json!("moved");
        }
        self.candidate.kits[key] = sheet;
        self.sample.judge_new_code(&self.candidate, &self.published)
    }
}

// The cases of one sheet: every ability that writes damage, its own hits, its mechanics and all.
fn cases<'a>(sheet: &Value, names: &'a [String]) -> Vec<(Part<'a>, f64)> {
    let writes = |part| changed(sheet, part, 0.0) != *sheet;
    let mut all = Vec::new();
    for key in names {
        if writes(Part::Hits(key)) {
            all.push((Part::Hits(key), 0.0));
        }
        if writes(Part::Ability(key)) {
            all.extend([(Part::Ability(key), 0.0), (Part::Ability(key), 10.0)]);
        }
    }
    if writes(Part::Mechanics) {
        all.push((Part::Mechanics, 0.0));
    }
    all.push((Part::All, 0.0));
    all
}

// The keys a sheet writes under, those only a piece names among them.
fn names(sheet: &Value) -> Vec<String> {
    let abilities = sheet["abilities"].as_array().unwrap().iter().map(name);
    let pieces = sheet["mechanics"].as_array().into_iter().flatten().map(|piece| key_of(piece).to_string());
    let mut all: Vec<String> = abilities.chain(pieces).collect();
    all.sort();
    all.dedup();
    all
}

#[test]
fn every_champion_of_the_published_database_is_guarded() {
    let kits = published_kits();
    let sample = Sample::new("sheets-base");
    let (mut published, mut candidate) = (sample.database(), sample.database());
    published.champions.truncate(1);
    candidate.champions.truncate(1);
    let mut guard = Guard { sample, published, candidate };
    let (mut passed, mut tried) = (Vec::new(), 0);
    for (key, sheet) in &kits {
        guard.of(key, sheet);
        for moved in [false, true] {
            let same = guard.judge(key, sheet.clone(), moved);
            assert!(same.change.is_empty() && same.code_jumps.is_empty(), "{key}: {:?}", same.change);
        }
        let names = names(sheet);
        for (part, by) in cases(sheet, &names) {
            tried += 1;
            let held = guard.judge(key, changed(sheet, part, by), true).change;
            let of_damage = |code: &str| code == codes::SHEET_JUMP || code == codes::DAMAGE_LOST;
            if !held.iter().any(|reason| of_damage(&reason.code)) {
                passed.push(format!("{key} {part:?} x{by}"));
            }
        }
    }
    println!("{} champions, {tried} cases", kits.len());
    assert!(kits.len() >= 173 && tried > 5 * kits.len(), "{} champions, {tried} cases", kits.len());
    assert!(passed.is_empty(), "{} passed: {passed:?}", passed.len());
}
