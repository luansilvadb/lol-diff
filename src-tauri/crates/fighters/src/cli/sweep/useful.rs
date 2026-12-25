//! Whether each finished item, and each passive on it, changes any fight for the better.

use combat::{simulate_steady, Ability, Fighter, Scene};
use fighters::{prepare, Prepared, Sheets};
use serde_json::{json, Value};

use super::measure::{enemy, mender};
use super::run::{person, shared};
use super::{finished, round};

/// Seconds of margin under which nothing is said to change.
const NOTHING: f64 = 0.02;
const SCENES: [(&str, Scene); 3] = [("lane", Scene::Lane), ("encounter", Scene::Encounter), ("team", Scene::TeamFight)];

pub fn items(sheets: &Sheets) -> Value {
    let mut champions: Vec<&str> = sheets.champions().map(|champion| champion.id.as_str()).collect();
    champions.sort_unstable();
    // An ally beside them, or half of the support items would have nobody to help.
    let everyone: Vec<Prepared> = champions
        .iter()
        .filter_map(|champion| {
            let mut person = person(champion, 14);
            (person.alone, person.spells) = (false, vec![4, 14]);
            prepare(sheets, &person)
        })
        .collect();
    let ally = enemy();
    let margin = |fighter: Fighter, scene| {
        let mine = [fighter, ally.clone()];
        let theirs = [enemy(), mender()];
        simulate_steady(scene, &mine, &theirs).map_or(0.0, |outcome| outcome.margin)
    };
    let lines = shared(&finished(sheets), |item| {
        let mut best = (f64::MIN, "", "");
        let mut worst = (f64::MAX, "", "");
        let mut passives: Vec<(String, f64)> = Vec::new();
        // One champion in four is enough of a crowd, and different ones for each item.
        for (n, prepared) in everyone.iter().enumerate().skip(item.id as usize % 4).step_by(4) {
            let (whole, origins) = prepared.explained(&[(item.id, 0.0)]);
            for (scene, of) in SCENES {
                let with = margin(whole.clone(), of);
                let gain = with - margin(prepared.with(&[]), of);
                if gain > best.0 {
                    best = (gain, champions.get(n).copied().unwrap_or(""), scene);
                }
                if gain < worst.0 {
                    worst = (gain, champions.get(n).copied().unwrap_or(""), scene);
                }
                for piece in &item.pieces {
                    let mut without = whole.clone();
                    let mut from = origins.effects.iter();
                    let mut held = 0;
                    without.effects.retain(|_| {
                        let its = from.next() == Some(&piece.name);
                        held += usize::from(its);
                        !its
                    });
                    // An active keeps its place, for others are known by theirs, and does nothing.
                    for (n, from) in origins.abilities.iter().enumerate().filter(|(_, from)| **from == piece.name) {
                        held += from.len();
                        without.abilities[n] = Ability { cooldown: 60.0, ..Ability::default() };
                    }
                    if held == 0 {
                        continue;
                    }
                    let gain = with - margin(without, of);
                    match passives.iter_mut().find(|(name, _)| *name == piece.name) {
                        Some(known) => known.1 = known.1.max(gain),
                        None => passives.push((piece.name.clone(), gain)),
                    }
                }
            }
        }
        let idle: Vec<&String> = passives.iter().filter(|(_, gain)| *gain < NOTHING).map(|(name, _)| name).collect();
        json!({
            "item": item.name,
            "gain": round(best.0),
            "champion": best.1,
            "scene": best.2,
            "passives": passives.iter().map(|(name, gain)| json!({ "name": name, "gain": round(*gain) })).collect::<Vec<_>>(),
            "worst": { "gain": round(worst.0), "champion": worst.1, "scene": worst.2 },
            "changes_nothing": best.0 < NOTHING,
            "idle_passives": idle,
        })
    });
    json!(lines)
}
