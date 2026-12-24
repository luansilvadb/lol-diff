//! Counter-pick suggestions and the champion detail's matchups.

use engine::knowledge::curated_counters;
use engine::{champion_matchups, suggest_counters, CounterPick, Db, Overrides};
use serde_json::{json, Value};

use crate::common::{champ, db, parse};

fn suggest(db: &Db, request: Value) -> Vec<CounterPick> {
    suggest_counters(db, &parse(request)).unwrap()
}

#[test]
fn counters_respect_role_and_exclusions() {
    let db = db();
    let recs = suggest(&db, json!({ "role": "TOP", "enemyId": "Darius", "excludeIds": ["Vayne"] }));
    assert!(!recs.is_empty());
    assert!(recs.iter().all(|r| champ(&db, &r.id).positions.iter().any(|p| p == "TOP")));
    assert!(!recs.iter().any(|r| r.id == "Vayne" || r.id == "Darius"));
    assert!(recs[0].score >= recs[recs.len() - 1].score);
}

#[test]
fn known_counters_rank_high() {
    let db = db();
    let recs = suggest(&db, json!({ "role": "MIDDLE", "enemyId": "Zed", "limit": 8 }));
    let known = curated_counters("Zed").unwrap();
    assert!(recs.iter().any(|r| known.contains(&r.id.as_str())));
}

#[test]
fn blind_pick_works_without_an_opponent() {
    assert!(!suggest(&db(), json!({ "role": "SUPPORT" })).is_empty());
}

#[test]
fn matchups_list_strong_and_weak_champions() {
    let m = champion_matchups(&db(), "Darius", &Overrides::default()).unwrap();
    assert!(m.weak.iter().any(|id| id == "Vayne"));
    assert!(!m.strong.is_empty());
}

#[test]
fn counter_picks_without_enemies_are_blind_picks_for_the_chosen_role() {
    let recs = suggest(&db(), json!({ "enemyId": null, "role": "JUNGLE", "enemyIds": [] }));
    assert!(!recs.is_empty(), "blind picks");
}
