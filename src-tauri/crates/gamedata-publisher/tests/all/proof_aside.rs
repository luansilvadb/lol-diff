//! A `utility` entry answers only for what reaches no champion: a place that merely sets a hit off
//! is not whom it lands on.

use gamedata_publisher::proof::{prove, Code, Kind};
use serde_json::json;

use crate::proof_world::World;

// Whether `what` is told as missing from an item that says `text` and sets it aside as `kind`; the
// answer is how sure the proof is of it.
fn told(kind: &str, what: &str, text: &str) -> Option<bool> {
    let mut world = World::new();
    let said = json!([{ "name": "Slay", "text": text }]);
    world.english.items.get_mut(&9001).unwrap().effects = Some(serde_json::from_value(said).unwrap());
    world.gear["items"][0]["pieces"] = json!([]);
    world.gear["items"][0]["utility"] = json!([{ "kind": kind, "name": "Slay" }]);
    let mut found = prove(&world.base(), Kind::Item, "9001").into_iter();
    found.find(|f| f.code == Code::Missing && f.what.starts_with(what)).map(|f| f.sure)
}

#[test]
fn what_a_place_only_sets_off_is_told() {
    for text in [
        "When a nearby minion dies, your next Attack deals 40 bonus magic damage.",
        "Upon hitting a turret, your next Attack deals 40 bonus magic damage.",
        "If a minion dies nearby, your next Attack deals 40 bonus magic damage.",
        "Minion kills grant Fury, which makes your next Attack deal 40 bonus magic damage.",
        "After killing a minion your next Attack deals 40 bonus magic damage.",
        "Killing a minion grants a stack and at 10 stacks your next Attack deals 40 bonus magic damage.",
        "Attacks against minions grant a stack and at 10 stacks your next Attack deals 40 bonus magic damage.",
        "When you deal damage to a minion, your next Attack deals 40 bonus magic damage.",
        "Attacks on a turret shock it, and your next Attack deals 40 bonus magic damage.",
    ] {
        assert_eq!(told("Waveclear", "magic damage", text), Some(true), "{text}");
    }
}

#[test]
fn a_list_of_places_or_of_hitters_does_not_part_damage_from_whom_it_reaches() {
    for text in [
        "Attacks against monsters, structures, and wards deal 20 bonus magic damage.",
        "Against minions, your Abilities and your Attacks deal 5 bonus magic damage.",
        "Minions take 20 bonus magic damage.",
        "Attacks deal an additional 45 magic damage to large monsters and minions.",
    ] {
        assert_eq!(told("Waveclear", "magic damage", text), None, "{text}");
    }
    let stride = "While out of combat, gain 30 Armor, and gain 20 Move Speed.";
    assert_eq!(told("OutOfCombatSpeed", "move speed", stride), None);
}

// The place may well be whom the hit lands on, and may not: nobody is warned of it.
#[test]
fn a_place_that_may_be_whom_the_hit_lands_on_is_left_in_doubt() {
    for text in [
        "Your Attacks burn minions for 20 magic damage.",
        "Damaging monsters deals an additional 40 magic damage.",
        "When fighting against monsters, deal 40 bonus magic damage.",
    ] {
        assert_eq!(told("Jungle", "magic damage", text), Some(false), "{text}");
    }
}

// A target the rules cannot read is no ground for a certainty, and no more is a later hit told
// after a statement of its own about the place.
#[test]
fn a_target_the_rules_cannot_read_is_left_in_doubt() {
    for text in [
        "Your next Attack against a lane minion deals 40 bonus magic damage.",
        "After 3 seconds in combat, deal 40 bonus magic damage to each nearby monster.",
        "When attacking, deal 20 bonus magic damage to super minions.",
        "Attacks deal 40 bonus magic damage to non-epic monsters when they hit.",
        "Your next Attack strikes a minion for 40 bonus magic damage.",
        "Your next Attack against an enemy lane minion deals 40 bonus magic damage.",
        "Attacks against minions grant Fury, which makes your next Attack deal 40 bonus magic damage.",
        "Attacks against minions grant a stack, at 10 stacks your next Attack deals 40 bonus magic damage.",
    ] {
        assert_eq!(told("Waveclear", "magic damage", text), Some(false), "{text}");
    }
}
