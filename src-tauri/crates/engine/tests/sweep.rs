//! Timing, run by hand in release: every build and counter list of a database (what the data robot
//! works out before publishing) and single answers. ENGINE_SWEEP_CANDIDATE and
//! ENGINE_SWEEP_PUBLISHED name two database folders.

use std::collections::BTreeSet;
use std::fs;
use std::hint::black_box;
use std::time::Instant;

use engine::old_items::recommend_build;
use engine::{suggest_counters, Build, BuildRequest, CounterRequest, Db, Field};
use serde_json::json;

const ENEMIES: [Option<&str>; 5] = [None, Some("Darius"), Some("Ahri"), Some("Jinx"), Some("Leona")];
const ROLES: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

fn database(variable: &str) -> Db {
    let dir = std::env::var(variable).unwrap_or_else(|_| panic!("{variable} is not set"));
    let db = Db::read(|file| fs::read_to_string(format!("{dir}/{file}")).ok());
    assert!(!db.champions().is_empty(), "{dir} holds no database");
    db
}

fn build(db: &Db, champion: &str, role: Option<&str>, enemy: Option<&str>) -> Option<Build> {
    let request = BuildRequest {
        champion_id: champion.to_string(),
        role: role.map_or(Field::Absent, |role| Field::Value(role.to_string())),
        enemy_id: Field::from(enemy.map(String::from)),
        enemy_ids: Field::Value(enemy.into_iter().map(|e| Some(e.to_string())).collect()),
        ..BuildRequest::default()
    };
    recommend_build(db, &request).ok()
}

// The three core items, in any order.
fn main_build(build: &Build) -> Vec<u32> {
    let mut ids: Vec<u32> = build.core.iter().map(|item| item.id).collect();
    ids.sort_unstable();
    ids
}

fn published(db: &Db, champion: &str, role: Option<&str>, enemy: Option<&str>) -> Option<Vec<u32>> {
    let positions = &db.champion(champion)?.positions;
    let played = role.map_or(positions.is_empty(), |role| positions.iter().any(|p| p == role));
    let enemy = enemy.filter(|id| db.champion(id).is_some());
    played.then(|| build(db, champion, role, enemy)).flatten().map(|b| main_build(&b))
}

fn sweep(db: &Db, before: &Db) -> serde_json::Value {
    let (mut total, mut failures, mut compared, mut same) = (0u32, 0u32, 0u32, 0u32);
    let mut changed = BTreeSet::new();
    let enemies: Vec<Option<&str>> =
        ENEMIES.into_iter().filter(|e| e.is_none_or(|id| db.champion(id).is_some())).collect();
    for champion in db.champions() {
        let mut roles: Vec<Option<&str>> = champion.positions.iter().map(|p| Some(p.as_str())).collect();
        if roles.is_empty() {
            roles.push(None);
        }
        for role in roles {
            for &enemy in &enemies {
                total += 1;
                let Some(now) = build(db, &champion.id, role, enemy) else {
                    failures += 1;
                    continue;
                };
                if let Some(was) = published(before, &champion.id, role, enemy) {
                    compared += 1;
                    if was == main_build(&now) {
                        same += 1;
                    } else {
                        changed.insert(champion.id.clone());
                    }
                }
                let missing = now.full.iter().chain(&now.order).any(|&id| db.item(id).is_none());
                failures += u32::from(now.core.is_empty() || now.full.is_empty() || missing);
            }
        }
    }
    for champion in before.champions() {
        let kept = db.champion(&champion.id).map(|c| &c.positions);
        for _ in champion.positions.iter().filter(|role| !kept.is_some_and(|kept| kept.contains(role))) {
            compared += enemies.len() as u32;
            changed.insert(champion.id.clone());
        }
    }
    for role in ROLES {
        for &enemy in &enemies {
            total += 1;
            let request: CounterRequest = serde_json::from_value(json!({ "role": role, "enemyId": enemy })).unwrap();
            let picks = suggest_counters(db, &request).map(|picks| picks.len()).unwrap_or(0);
            failures += u32::from(picks == 0);
        }
    }
    let percent = (1000.0 * f64::from(same) / f64::from(compared) + 0.5).floor() / 10.0;
    json!({ "total": total, "failures": failures, "compared": compared, "samePercent": percent, "changed": changed })
}

fn average(label: &str, times: u32, mut answer: impl FnMut()) {
    let start = Instant::now();
    (0..times).for_each(|_| answer());
    println!("{label}: {:.1} µs", start.elapsed().as_secs_f64() * 1e6 / f64::from(times));
}

#[test]
#[ignore = "needs ENGINE_SWEEP_CANDIDATE and ENGINE_SWEEP_PUBLISHED"]
fn time_the_engine() {
    let db = database("ENGINE_SWEEP_CANDIDATE");
    let before = database("ENGINE_SWEEP_PUBLISHED");
    let start = Instant::now();
    let result = sweep(&db, &before);
    println!("sweep: {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
    println!("result: {result}");

    let enemies = ["Caitlyn", "Malphite", "Sejuani", "Lux", "Leona"];
    let select: BuildRequest = serde_json::from_value(json!({
        "championId": "Jinx", "enemyId": "Caitlyn", "enemyIds": enemies, "role": "BOTTOM",
    }))
    .unwrap();
    let mut live = select.clone();
    live.owned_items = Field::Value(vec![Some(3032.0), Some(3006.0)]);
    live.enemy_items = serde_json::from_value(json!({ "Lux": [6655, 3089], "Malphite": [3068, 3075] })).unwrap();
    live.enemy_levels = serde_json::from_value(json!({ "Lux": 13, "Malphite": 12, "Caitlyn": 13 })).unwrap();
    live.gold = Field::Value(1300.0);
    let counters: CounterRequest = serde_json::from_value(json!({
        "role": "MIDDLE", "enemyId": "Zed", "enemyIds": ["Zed", "Jinx", "Darius"], "allyIds": ["Malphite", "Vi"],
    }))
    .unwrap();
    for request in [("recommendBuild, champion select", &select), ("recommendBuild, in a match", &live)] {
        average(request.0, 2000, || drop(black_box(recommend_build(&db, black_box(request.1)))));
    }
    average("suggestCounters", 2000, || drop(black_box(suggest_counters(&db, black_box(&counters)))));
}
