//! The pieces beside the abilities: what one counts is not lost for having moved into it.

use gamedata::kit::Mechanic;
use gamedata_publisher::proof::{compare, knows_piece, prove, Code, Compared, Finding, Kind};
use serde_json::{json, Value};

use crate::proof_world::{hit, World};

fn told(published: &World, candidate: &World) -> Vec<Finding> {
    let (published, candidate) = (published.base(), candidate.base());
    let same = |_: Kind, _: &str| true;
    let compared =
        Compared { candidate: &candidate, published: &published, same: &same, identical: &same, same_reading: false };
    compare(&compared).into_iter().flat_map(|decision| decision.findings).collect()
}

fn with(pieces: Value) -> World {
    let mut world = World::new();
    world.kits["probe"]["mechanics"] = pieces;
    world
}

// The heal of Q taken out of the key, `pieces` in the sheet instead.
fn unhealed(pieces: Value) -> World {
    let mut world = with(pieces);
    world.q("probe")["hits"] = json!([hit("Magic")]);
    world
}

fn ranked_by_q(kind: &str) -> Value {
    let mut ranked = hit(kind);
    ranked["ranks_of"] = json!("Q");
    ranked
}

// Serde names every variant there is when it meets one there is not.
#[test]
fn every_kind_of_piece_is_known_to_the_proof() {
    let error = serde_json::from_value::<Mechanic>(json!("NoSuchPiece")).unwrap_err().to_string();
    let listed = error.split_once("expected one of ").expect("the variants, listed").1;
    let kinds: Vec<&str> = listed.split('`').skip(1).step_by(2).collect();
    assert!(kinds.contains(&"EveryNth") && kinds.contains(&"Restores"), "{kinds:?}");
    let unknown: Vec<&&str> = kinds.iter().filter(|kind| !knows_piece(kind)).collect();
    assert!(unknown.is_empty(), "say in proof/pieces.rs what these do: {unknown:?}");
}

#[test]
fn a_heal_given_back_by_a_piece_is_still_a_heal() {
    let one = json!({ "t": [{ "c": [0.5] }] });
    let back = json!([{ "GivesBack": { "slot": "Q", "seconds": 1.5, "first": one, "first_seconds": 0.0, "share": one } }]);
    assert_eq!(told(&World::new(), &unhealed(back)), []);
    assert!(told(&World::new(), &unhealed(json!([]))).iter().any(|f| f.code == Code::Lost && f.at == "Q"));
}

// "Restores health and mana": the piece gives the mana back and says nothing of the health.
#[test]
fn mana_given_back_by_a_piece_is_no_heal() {
    let mana = json!([{ "Restores": { "slot": "Q", "on": ["Takedown"], "amount": hit("Magic")["formula"], "share": 1.0 } }]);
    let lacking = |mechanics: Value| {
        let mut world = unhealed(mechanics);
        world.english.champions.get_mut("Probe").unwrap().spells[0].description = "Restores health and mana.".into();
        let found = prove(&world.base(), Kind::Champion, "Probe").into_iter().filter(|f| f.code == Code::Missing);
        found.map(|f| f.what.split(':').next().unwrap_or_default().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(lacking(json!([])), ["healing", "mana or energy given back"]);
    assert_eq!(lacking(mana.clone()), ["healing"]);
    assert!(told(&World::new(), &unhealed(mana)).iter().any(|f| f.code == Code::Lost && f.what.contains("healing")));
}

#[test]
fn a_blow_ranked_by_a_key_is_that_key_s_wherever_its_piece_hangs() {
    let waits = |blow: Value| {
        json!([{ "OnCooldown": { "counted": ["Takedown"], "cooldown": { "t": [{ "c": [45.0] }] }, "hits": [blow] } }])
    };
    assert_eq!(told(&World::new(), &unhealed(waits(ranked_by_q("Heal")))), []);
    // Ranked by no key, it is the passive's and Q has lost it.
    assert!(told(&World::new(), &unhealed(waits(hit("Heal")))).iter().any(|f| f.code == Code::Lost));
}

#[test]
fn an_area_a_piece_spreads_to_is_still_an_area() {
    let mut published = World::new();
    published.q("probe")["target"] = json!("Area");
    let spreads = json!([{ "Spreads": { "on": [{ "Hit": "Q" }], "every": 1, "over": "Area", "hits": [hit("Magic")] } }]);
    assert_eq!(told(&published, &with(spreads)), []);
}

#[test]
fn a_part_that_depends_on_something_the_fight_weighs_is_counted() {
    let mut published = World::new();
    published.q("probe")["hits"] = json!([hit("Magic"), hit("Heal"), hit("Shield")]);
    let mut candidate = World::new();
    let mut shield = hit("Shield");
    shield["when"] = json!("IfCondition");
    candidate.q("probe")["hits"] = json!([hit("Magic"), hit("Heal"), shield]);
    assert!(told(&published, &candidate).iter().any(|f| f.what.contains("hit Shield")));
    candidate.q("probe")["depends"] = json!([{ "what": "Shield", "on": "Spot" }]);
    assert_eq!(told(&published, &candidate), []);
}

#[test]
fn being_safe_from_far_off_stands_for_a_damage_reduction_and_neither_raises_damage() {
    let reduces = json!([{ "stat": "DamageReduction", "amount": { "t": [{ "c": [0.3] }] } }]);
    let mut published = World::new();
    published.q("probe")["boosts"] = reduces.clone();
    let mut candidate = World::new();
    candidate.q("probe")["states"] = json!([{ "kind": "Shrouded", "seconds": null, "within": 450.0 }]);
    assert_eq!(told(&published, &candidate), []);
    let mut words = World::new();
    words.q("probe")["boosts"] = reduces;
    words.english.champions.get_mut("Probe").unwrap().spells[0].description.push_str(" Deals increased damage.");
    let found = prove(&words.base(), Kind::Champion, "Probe");
    assert!(found.iter().any(|f| f.what.starts_with("more damage")), "{found:?}");
}

// A world whose Q also comes in these forms.
fn formed(pieces: Value, forms: &[&str]) -> World {
    let mut world = with(pieces);
    for form in forms {
        let mut other = world.kits["probe"]["abilities"][1].clone();
        other["form"] = json!(form);
        world.kits["probe"]["abilities"].as_array_mut().unwrap().push(other);
    }
    world
}

fn left_out(world: &World) -> Vec<String> {
    let found = prove(&world.base(), Kind::Champion, "Probe");
    found.into_iter().filter(|f| f.code == Code::LeftOut).map(|f| f.what).collect()
}

#[test]
fn what_another_build_fights_is_no_gap() {
    let chosen = json!([{ "ChosenForm": { "sturdy": "Stone", "deadly": "Wind" } }]);
    assert_eq!(left_out(&formed(chosen, &["Stone", "Wind"])), Vec::<String>::new());
    // A form nothing chooses is still left out.
    assert!(!left_out(&formed(json!([]), &["Stone"])).is_empty());
    let wait = json!({ "t": [{ "c": [30.0] }] });
    let awakens = |leaning: &str, slot: &str| {
        json!({ "Awakens": { "leaning": leaning, "slot": slot, "cooldown": wait, "hits": [hit("Magic")] } })
    };
    let awakened = with(json!([awakens("Attack", "Q"), awakens("Health", "W")]));
    assert_eq!(left_out(&awakened), Vec::<String>::new());
}
