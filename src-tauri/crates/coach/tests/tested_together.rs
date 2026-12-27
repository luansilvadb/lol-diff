//! Items that were each tried with the champion, and that nobody builds together, are not in the
//! same build: not in the one told, not in the other way to begin, not in what an explanation
//! names. The build goes on from what somebody has.

mod common;

use coach::tested::Tried;
use coach::{why_all, Match, Typical};
use common::tries::{all, apart, boots, but, buys, drawn, finished, large, little, often, played};
use common::{holding, world, World};

fn table(world: &World, who: &str, tried: &Tried) -> Typical {
    played(world, who, tried, &[], &often)
}

/// Everything there is, but for these pairs.
fn split(world: &World, pairs: &[(u32, u32)]) -> Tried {
    Tried {
        apart: apart(pairs),
        ..all(world)
    }
}

/// The same person in the middle of the match, with these items.
fn later(known: &Match, items: &[u32]) -> Match {
    let mut later = known.clone();
    later.minute = 14.0;
    later.me.items = holding(items);
    later
}

#[test]
fn two_items_nobody_builds_together_are_not_in_the_same_build() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(1, 0), (2, 2), (3, 3), (4, 4)] {
        let (who, known) = drawn(world, seed, lane);
        let free = large(world, &buys(world, &world.typical, &known).order);
        let tried = split(world, &[(free[0], free[1]), (free[0], free[2])]);
        let answer = buys(world, &table(world, &who, &tried), &known);
        let (other, _) = answer.runner_up.expect("there are other ways");
        for order in [answer.order, other] {
            let goes = |&id: &u32| tried.apart.goes(id, &order);
            assert!(order.iter().all(goes), "{who}: {order:?}");
            assert!(large(world, &order).len() >= 4, "{who}: {order:?}");
        }
    }
}

#[test]
fn the_build_goes_on_from_the_item_somebody_has_finished() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 5, 2);
    let first = large(world, &buys(world, &world.typical, &known).order)[0];
    let known = later(&known, &[first]);
    let ask = |tried: &Tried| buys(world, &table(world, &who, tried), &known);
    let free = ask(&all(world));
    let next = large(world, &free.order)[0];
    let order = ask(&split(world, &[(first, next)])).order;
    assert!(!order.contains(&next), "{who}: {order:?}");
    // With nothing left that goes with it, it is not asked about.
    let others = but(&finished(world), &[first]).into_iter();
    let alone: Vec<(u32, u32)> = others.map(|other| (first, other)).collect();
    assert_eq!(ask(&split(world, &alone)), free, "{who}");
}

#[test]
fn the_second_option_of_an_explanation_was_tried_too() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 7, 3);
    let (sheets, effort) = (&world.sheets, little());
    let order = buys(world, &world.typical, &known).order;
    let ask = |tried: &Tried| -> Vec<(u32, Option<u32>)> {
        let table = table(world, &who, tried);
        let all = why_all(sheets, &table, &known, &order, &order, &effort).expect("a sheet");
        let second = |why: coach::Why| (why.item, why.second.map(|(id, _)| id));
        all.into_iter().map(second).collect()
    };
    let items = large(world, &order);
    let free = ask(&all(world));
    let named = |told: &[(u32, Option<u32>)], of: u32| {
        let one = told.iter().find(|(item, _)| *item == of);
        one.expect("the match gets to it").1
    };
    let [first, second] = [items[0], items[1]].map(|id| named(&free, id).expect("there are many"));

    let never = Tried {
        items: but(&finished(world), &[first, second]),
        ..all(world)
    };
    assert!(ask(&never)
        .iter()
        .all(|(_, id)| *id != Some(first) && *id != Some(second)));
    // Tried with the champion, but not where it would go, or not with the rest of the build.
    let late = Tried {
        first: but(&finished(world), &[first]),
        ..split(world, &[(second, items[0])])
    };
    let told = ask(&late);
    assert_ne!(named(&told, items[0]), Some(first), "{who}");
    assert_ne!(named(&told, items[1]), Some(second), "{who}");

    // Nothing else was ever tried: there is no second to name.
    let only = Tried {
        items: items.clone(),
        first: items.clone(),
        second: items,
        unworn: but(&boots(world), &order),
        ..all(world)
    };
    let told = ask(&only);
    assert!(
        !told.is_empty() && told.iter().all(|(_, id)| id.is_none()),
        "{who}: {told:?}"
    );
}
