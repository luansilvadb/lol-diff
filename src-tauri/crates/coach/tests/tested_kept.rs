//! The table of what was tried that is kept with the code: small, whole, and true to the game.

mod common;

use std::collections::BTreeMap;

use advisor::Apart;
use coach::tested::{ByLane, Enough, Tested, Tried, ALL, KEPT};
use coach::Typical;
use common::tries::{boots, but, buys, drawn, large, made};
use common::{holding, world, LANES};

const LONG_SWORD: u32 = 1036;
const DAGGER: u32 = 1042;

fn kept() -> Tested {
    serde_json::from_str(KEPT).expect("the table reads")
}

fn lists(table: &Tested) -> impl Iterator<Item = (&String, &Tried)> {
    let all = table.champions.iter();
    all.flat_map(|(champion, lanes)| lanes.values().map(move |tried| (champion, tried)))
}

#[test]
fn it_is_small_and_says_how_it_was_counted() {
    let table = kept();
    // What goes with the keystone and with the ability finished first is less than the pairs of
    // items are: 262 lanes, with a few lists each.
    let choices = serde_json::to_string(&table.choices);
    let choices = choices.expect("a table is JSON").len();
    assert!(
        choices < 20_000,
        "{choices} bytes of what goes with choices"
    );
    // The orders of the abilities and the starts have limits of their own, in `tested_keys_count.rs`
    // and `tested_outset_count.rs`.
    // How often each was tried is three figures a thing, for some 130 of them in each of 435 lists.
    let usage = serde_json::to_string(&table.usage).expect("a table is JSON");
    assert!(usage.len() < 170_000, "{} bytes of how often", usage.len());
    let mut alone = Tested {
        choices: ByLane::default(),
        skills: ByLane::default(),
        outset: ByLane::default(),
        usage: ByLane::default(),
        ..table.clone()
    };
    let bought = serde_json::to_string(&alone)
        .expect("a table is JSON")
        .len();
    let lanes = alone.champions.values_mut();
    for tried in lanes.flat_map(BTreeMap::values_mut) {
        tried.apart = Apart::default();
    }
    let alone = serde_json::to_string(&alone)
        .expect("a table is JSON")
        .len();
    assert!(alone < 120_000, "{alone} bytes of what was tried");
    let pairs = bought - alone;
    assert!(pairs < 44_000, "{pairs} bytes of what goes with what");
    let text = serde_json::to_string(&table).expect("a table is JSON");
    assert_eq!(text, KEPT.trim_end());
    assert_eq!(table.enough, Enough::default());
    assert!(table.players > 1_000_000, "{} players", table.players);
}

#[test]
fn every_list_has_a_whole_build_and_two_spells_to_choose_from() {
    let table = kept();
    for (champion, tried) in lists(&table) {
        assert!(tried.items.len() >= 6, "{champion}: {:?}", tried.items);
        for place in [&tried.first, &tried.second] {
            let known = place.iter().all(|id| tried.items.contains(id));
            assert!(known && !place.is_empty(), "{champion}: {place:?}");
        }
        assert!(tried.spells.len() >= 2, "{champion}: {:?}", tried.spells);
        assert!(tried.runes.len() >= 6, "{champion}: {:?}", tried.runes);
    }
    assert!(table
        .champions
        .values()
        .all(|lanes| lanes.contains_key(ALL)));
}

/// Counted in one lane, where people play the champion in one way or another.
#[test]
fn whatever_a_build_begins_with_there_is_a_whole_one_that_goes_with_it() {
    let table = kept();
    let mut pairs = 0;
    for (champion, lanes) in &table.champions {
        assert_eq!(lanes[ALL].apart, Apart::default(), "{champion}");
        for (lane, tried) in lanes {
            pairs += tried.apart.0.len();
            // What may be recommended there: boots, what is new, and what only goes with a choice.
            let own = table
                .choices
                .get(champion)
                .and_then(|lanes| lanes.get(lane));
            let own: Vec<u32> = own
                .iter()
                .flat_map(|one| one.own.values().flatten().copied())
                .collect();
            let known = |id: u32| {
                let bought = tried.items.contains(&id) || own.contains(&id) || table.is_new(id);
                bought && !tried.unworn.contains(&id)
            };
            let of = |&(a, b): &(u32, u32)| a < b && known(a) && known(b);
            assert!(tried.apart.0.iter().all(of), "{champion} {lane}");
            for &first in &tried.first {
                let mut build = vec![first];
                // Whoever begins with an item of a rare style has the others of that style too.
                for &id in own.iter().chain(&tried.items) {
                    if !build.contains(&id) && tried.apart.goes(id, &build) {
                        build.push(id);
                    }
                }
                assert!(build.len() >= 5, "{champion} {lane}: {build:?}");
            }
        }
    }
    assert!(pairs > 1_000, "{pairs} pairs");
}

#[test]
fn whoever_and_whatever_is_in_it_is_in_the_game() {
    let Some(world) = world() else { return };
    let table = kept();
    for champion in &world.champions {
        assert!(
            table.champions.contains_key(&champion.id),
            "{}",
            champion.id
        );
    }
    let known = |ids: &[u32], has: &dyn Fn(u32) -> bool| ids.iter().all(|&id| has(id));
    let item = |id: u32| world.gear.items.iter().any(|one| one.id == id);
    let rune = |id: u32| world.gear.runes.iter().any(|one| one.id == id);
    let spell = |id: u32| world.gear.spells.iter().any(|one| one.id == id);
    for (champion, tried) in lists(&table) {
        assert!(known(&tried.items, &item), "{champion}: {:?}", tried.items);
        let pair = |id: u32| boots(world).contains(&id);
        assert!(
            known(&tried.unworn, &pair),
            "{champion}: {:?}",
            tried.unworn
        );
        assert!(known(&tried.runes, &rune), "{champion}: {:?}", tried.runes);
        assert!(
            known(&tried.spells, &spell),
            "{champion}: {:?}",
            tried.spells
        );
    }
}

/// In the middle of a match, with nothing recommended before.
#[test]
fn whoever_opens_the_app_with_a_cheap_part_is_told_of_what_people_begin_with() {
    let Some(world) = world() else { return };
    let tested = kept();
    let table = Typical {
        tested: Some(tested.clone()),
        ..Typical::default()
    };
    let mut seen = 0;
    for (lane, (name, _)) in LANES.iter().enumerate() {
        for (seed, part) in [(21, LONG_SWORD), (22, LONG_SWORD), (23, DAGGER)] {
            let (who, mut known) = drawn(world, seed, lane);
            known.minute = 5.0;
            known.me.items = holding(&[part]);
            let tried = tested.tried(&who, *name).expect("in the table");
            let worn = but(&boots(world), &tried.unworn);
            if made(world, &[&tried.first[..], &worn].concat(), part).is_empty() {
                continue;
            }
            seen += 1;
            let order = buys(world, &table, &known).order;
            let first = large(world, &order)[0];
            let usual = tried.first.contains(&first) || tested.is_new(first);
            assert!(usual, "{who} with {part}: {order:?}");
            let odd = order.iter().find(|id| tried.unworn.contains(id));
            assert_eq!(odd, None, "{who} with {part}: {order:?}");
        }
    }
    assert!(seen >= 5, "{seen} had something to begin with");
}
