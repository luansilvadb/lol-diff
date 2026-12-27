//! The engine only recommends items that real players have tried with the champion. Among those, how
//! often they did says nothing: the fights choose.

mod common;

use coach::tested::Tried;
use common::tries::{all, brings, but, buys, drawn, finished, large, often, played, OFTEN};
use common::{holding, world};

#[test]
fn an_item_never_tried_with_the_champion_is_not_recommended() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(1, 0), (2, 2), (3, 3)] {
        let (who, mut known) = drawn(world, seed, lane);
        let free = buys(world, &world.typical, &known);
        let never = large(world, &free.order)[..2].to_vec();
        let tried = Tried {
            items: but(&finished(world), &never),
            ..all(world)
        };
        let table = played(world, &who, &tried, &[], &often);
        let first = buys(world, &table, &known);
        // An answer from before the rule is not held on to either.
        known.previous = Some(free.previous.clone());
        for answer in [first, buys(world, &table, &known)] {
            let items = large(world, &answer.order);
            assert!(!items.is_empty(), "{who}: nothing to buy");
            assert!(
                items.iter().all(|id| tried.items.contains(id)),
                "{who}: {items:?}"
            );
        }
    }
}

#[test]
fn how_often_something_was_tried_changes_nothing() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 4, 1);
    let everything = all(world);
    let once = played(world, &who, &everything, &[], &often);
    let answer = buys(world, &once, &known);
    let page = brings(world, &once, &known);
    // Twice as many for what was not chosen, and as few as still count for what was.
    let chosen = [&answer.order, &page.page.runes, &page.page.spells].map(Clone::clone);
    let chosen = chosen.concat();
    let twice = |id: u32| if chosen.contains(&id) { 100 } else { 2 * OFTEN };
    let other = played(world, &who, &everything, &[], &twice);
    assert_eq!(buys(world, &other, &known), answer, "{who}");
    assert_eq!(brings(world, &other, &known), page, "{who}");
}

#[test]
fn what_was_already_bought_is_never_refused() {
    let Some(world) = world() else { return };
    let (who, mut known) = drawn(world, 5, 3);
    let bought = large(world, &buys(world, &world.typical, &known).order)[0];
    known.minute = 14.0;
    known.me.items = holding(&[bought]);
    let table = |items: Vec<u32>| {
        let tried = Tried {
            items,
            ..all(world)
        };
        played(world, &who, &tried, &[], &often)
    };
    let tried = buys(world, &table(finished(world)), &known);
    let never = buys(world, &table(but(&finished(world), &[bought])), &known);
    assert_eq!(never, tried, "{who} holds {bought} either way");
    assert!(!never.buy_now.sell.contains(&bought) && !never.order.is_empty());
}

#[test]
fn a_new_item_is_only_for_who_already_goes_for_all_its_stats() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 6, 3);
    let free = buys(world, &world.typical, &known);
    let new = large(world, &free.order)[0];
    let old = but(&finished(world), &[new]);
    let ask = |items: &[u32]| {
        let tried = Tried {
            items: items.to_vec(),
            ..all(world)
        };
        let table = played(world, &who, &tried, &[new], &often);
        buys(world, &table, &known).order
    };
    assert_eq!(ask(&old), free.order, "{who} goes for all of it");
    let sheet = |id: u32| world.gear.items.iter().find(|item| item.id == id);
    for stat in sheet(new).expect("an item").stats.keys() {
        let gives = |id: &u32| sheet(*id).is_some_and(|item| item.stats.contains_key(stat));
        let (with, without): (Vec<u32>, Vec<u32>) = old.iter().partition(|id| gives(id));
        let order = ask(&[&with[..3], &without].concat());
        assert!(
            !order.contains(&new),
            "{who} has only three items of {stat:?}"
        );
    }
}

#[test]
fn a_champion_without_data_chooses_freely() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 7, 2);
    let table = played(world, "SomebodyElse", &all(world), &[], &often);
    let (items, page) = (buys(world, &table, &known), brings(world, &table, &known));
    assert_eq!(items, buys(world, &world.typical, &known), "{who}");
    assert_eq!(page, brings(world, &world.typical, &known), "{who}");
}
