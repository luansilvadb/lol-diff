//! What one question of a match has to know of those before.

use engine::plan::{match_question, usual, ItemQuestion, LastPlan, MatchMemory, Plan, SeenItem};
use engine::screens::MatchRequest;

use crate::common::{id, parse};
use crate::world::{db, playing};

fn follow(memory: &mut MatchMemory, request: &MatchRequest) -> ItemQuestion {
    let db = db();
    memory.follow(db, db.book().unwrap(), request);
    match_question(db, request, memory)
}

fn since(asked: &ItemQuestion) -> Vec<Option<f64>> {
    asked.me.items.iter().flatten().map(|item: &SeenItem| item.since).collect()
}

#[test]
fn an_item_keeps_the_minute_it_was_first_seen_and_a_purchase_is_noticed() {
    let (sword, dagger) = (id(db(), "Long Sword"), id(db(), "Dagger"));
    let mut memory = MatchMemory::default();
    let first = follow(&mut memory, &playing(6.0, 500.0, &[sword]));
    // Nobody was watching when it was bought.
    assert_eq!((since(&first), first.last_purchase, first.in_base), (vec![None], None, false));
    let bought = follow(&mut memory, &playing(8.0, 100.0, &[sword, dagger]));
    assert_eq!((since(&bought), bought.last_purchase, bought.in_base), (vec![None, Some(8.0)], Some(8.0), true));
    let later = follow(&mut memory, &playing(9.0, 300.0, &[dagger, sword]));
    assert_eq!((since(&later), later.last_purchase, later.in_base), (vec![Some(8.0), None], Some(8.0), false));
}

#[test]
fn dead_is_as_good_as_in_the_shop() {
    let mut request = playing(12.0, 900.0, &[]);
    request.me.dead = true;
    assert!(follow(&mut MatchMemory::default(), &request).in_base);
}

#[test]
fn boots_nobody_lists_are_held_all_the_same() {
    let db = db();
    let (plain, steelcaps) = (id(db, "Boots"), id(db, "Plated Steelcaps"));
    let held = |hidden: serde_json::Value| {
        let mut request = playing(12.0, 900.0, &[]);
        request.me.hidden_boots = Some(parse(hidden));
        let asked = follow(&mut MatchMemory::default(), &request);
        asked.me.items.unwrap().iter().map(|item| item.id).collect::<Vec<_>>()
    };
    // The pair of the rune is plain boots.
    assert_eq!(held(serde_json::json!({ "id": 2422, "finished": false })), [plain]);
    // Finished out of sight: the pair that is usual.
    assert_eq!(held(serde_json::json!({ "id": null, "finished": true })), [steelcaps]);
    assert_eq!(held(serde_json::json!({ "id": null, "finished": false })), Vec::<u32>::new());
}

#[test]
fn the_last_recommendation_goes_back_with_the_next_question_of_the_same_match_only() {
    let db = db();
    let mut memory = MatchMemory::default();
    let asked = follow(&mut memory, &playing(10.0, 500.0, &[]));
    let previous = LastPlan { order: vec![1, 2], minute: 10.0, ..LastPlan::default() };
    let plan = Plan { previous: Some(previous.clone()), settled: true, ..usual(db, db.book().unwrap(), &asked) };
    memory.remember(db, plan);
    assert_eq!(follow(&mut memory, &playing(10.5, 600.0, &[])).previous, Some(previous));
    // Someone else in the match, or the clock back at the start.
    let mut other = playing(11.0, 600.0, &[]);
    other.enemies[0].champion_id = Some("Teemo".into());
    assert!(!memory.is_of(&other) && !memory.is_of(&playing(0.5, 500.0, &[])));
    let fresh = follow(&mut memory, &playing(0.5, 500.0, &[]));
    assert_eq!((fresh.previous, fresh.last_purchase), (None, None));
}

#[test]
fn a_failure_takes_the_place_of_no_recommendation_and_is_tried_again() {
    let db = db();
    let mut memory = MatchMemory::default();
    let asked = follow(&mut memory, &playing(10.0, 500.0, &[]));
    let good = Plan { order: vec![1], buy: Some(Vec::new()), equipped: true, settled: true, ..usual(db, db.book().unwrap(), &asked) };
    memory.remember(db, good.clone());
    memory.remember(db, Plan { settled: false, ..good.clone() }.failed());
    assert!(memory.failure().is_some_and(|plan| plan.is_generic()));
    memory.retry();
    assert!(memory.failure().is_none() && memory.last() == Some(&good));
    // Only the reasons are missing: the items are told all the same.
    memory.remember(db, good.clone().failed());
    assert!(memory.failure().is_none() && memory.last().is_some_and(|plan| plan.reasoned));
    memory.retry();
    assert_eq!(memory.last(), Some(&good));
}

#[test]
fn a_request_older_than_the_last_brings_no_news() {
    let sword = id(db(), "Long Sword");
    let mut memory = MatchMemory::default();
    follow(&mut memory, &playing(10.0, 500.0, &[sword]));
    let late = follow(&mut memory, &playing(9.9, 700.0, &[]));
    assert_eq!((since(&late).len(), late.last_purchase), (1, None));
    assert_eq!(memory.latest().map(|request| request.minute), Some(10.0));
}
