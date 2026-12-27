//! Where an item was tried counts for the first two of a build, and boots are only those the
//! champion was tried with. What a part in the bag changes of that is in `tested_begun`.

mod common;

use coach::tested::Tried;
use coach::{Answer, Match, Typical};
use common::tries::{all, boots, but, buys, drawn, finished, large, often, played};
use common::{holding, world, World};

const BASIC_BOOTS: u32 = 1001;

fn table(world: &World, who: &str, tried: &Tried) -> Typical {
    played(world, who, tried, &[], &often)
}

/// The same person at a later minute, with these items.
fn later(known: &Match, minute: f64, items: &[u32]) -> Match {
    let mut later = known.clone();
    later.minute = minute;
    later.me.items = holding(items);
    later
}

/// What is told, and the other way to begin.
fn orders(answer: Answer) -> Vec<Vec<u32>> {
    let other = answer.runner_up.map(|(order, _)| order);
    [answer.order].into_iter().chain(other).collect()
}

#[test]
fn the_first_item_was_tried_as_the_first_and_the_second_as_the_second() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(1, 0), (2, 2), (3, 3), (4, 4)] {
        let (who, known) = drawn(world, seed, lane);
        let free = large(world, &buys(world, &world.typical, &known).order);
        // The two it likes best were tried by everybody, and only later on.
        let later = but(&finished(world), &free[..2]);
        let tried = Tried {
            first: later.clone(),
            second: later,
            ..all(world)
        };
        for order in orders(buys(world, &table(world, &who, &tried), &known)) {
            let items = large(world, &order);
            assert!(tried.first.contains(&items[0]), "{who}: {items:?}");
            assert!(tried.second.contains(&items[1]), "{who}: {items:?}");
        }
    }
}

#[test]
fn with_one_item_finished_the_next_was_tried_as_the_second() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 5, 2);
    let free = large(world, &buys(world, &world.typical, &known).order);
    let known = later(&known, 14.0, &free[..1]);
    let next = large(world, &buys(world, &world.typical, &known).order);
    let tried = Tried {
        // Were it still about the first, the best of all would do.
        first: next[..1].to_vec(),
        second: next[1..3].to_vec(),
        ..all(world)
    };
    for order in orders(buys(world, &table(world, &who, &tried), &known)) {
        let items = large(world, &order);
        assert!(tried.second.contains(&items[0]), "{who}: {items:?}");
    }
}

#[test]
fn with_two_items_finished_any_that_was_tried_may_be_next() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 6, 3);
    let free = large(world, &buys(world, &world.typical, &known).order);
    let known = later(&known, 20.0, &free[..2]);
    let everything = all(world);
    let anywhere = buys(world, &table(world, &who, &everything), &known);
    let next = large(world, &anywhere.order);
    let tried = Tried {
        first: next[1..2].to_vec(),
        second: next[1..2].to_vec(),
        ..everything
    };
    let answer = buys(world, &table(world, &who, &tried), &known);
    assert_eq!(answer, anywhere, "{who}");
}

#[test]
fn boots_never_tried_with_the_champion_are_not_recommended() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(7, 1), (8, 0)] {
        let (who, known) = drawn(world, seed, lane);
        let all_boots = boots(world);
        // The basic pair goes into every other, and says nothing of which one it will be.
        for known in [known.clone(), later(&known, 8.0, &[BASIC_BOOTS])] {
            let free = buys(world, &world.typical, &known).order;
            let worn = free.iter().copied().filter(|id| all_boots.contains(id));
            let tried = Tried {
                unworn: worn.collect(),
                ..all(world)
            };
            assert_eq!(tried.unworn.len(), 1, "{who}: {free:?}");
            for order in orders(buys(world, &table(world, &who, &tried), &known)) {
                assert!(!order.contains(&tried.unworn[0]), "{who}: {order:?}");
                assert!(order.iter().any(|id| all_boots.contains(id)), "{who}");
            }
        }
    }
}

/// What no shop sells is what a pair turns into, and goes by that pair.
#[test]
fn better_boots_go_by_the_pair_they_come_from() {
    let Some(world) = world() else { return };
    let (who, mut known) = drawn(world, 9, 3);
    let (pair, better) = (3006, 3172);
    let mut previous = buys(world, &world.typical, &known).previous;
    previous.order.retain(|id| !boots(world).contains(id));
    previous.order.push(better);
    known.previous = Some(previous);
    for (unworn, kept) in [(vec![], true), (vec![pair], false)] {
        let tried = Tried {
            unworn,
            ..all(world)
        };
        let answer = buys(world, &table(world, &who, &tried), &known);
        assert_eq!(answer.order.contains(&better), kept, "{who}");
    }
}

#[test]
fn a_place_nobody_can_tell_of_is_free() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 11, 0);
    let everything = all(world);
    let free = buys(world, &table(world, &who, &everything), &known);
    let silent = Tried {
        first: Vec::new(),
        second: Vec::new(),
        ..everything
    };
    assert_eq!(buys(world, &table(world, &who, &silent), &known), free);
}
