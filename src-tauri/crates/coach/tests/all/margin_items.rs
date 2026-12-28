//! Of items nothing is asked, so that every question comes back with purchases.

use coach::tested::{Tested, Usage};
use coach::{Lane, Match, Seat};

use crate::common::tries::{all, buys, drawn};
use crate::common::{shipped, world};
use crate::margin_choices::{table, telling, RARE, USUAL};

#[test]
fn an_item_is_chosen_by_the_fights_alone_however_rare_it_is() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(1, 0), (2, 2), (3, 3)] {
        let (who, known) = drawn(world, seed, lane);
        let table = table(world, &who, &all(world));
        let free = buys(world, &table, &known).order;
        assert!(!free.is_empty(), "{who}");
        let Some(tested) = &table.tested else {
            continue;
        };
        let Some(tried) = tested.champions[&who].values().next() else {
            continue;
        };
        let shares = |ids: &[u32]| {
            let share = |id| if free.contains(id) { RARE } else { USUAL };
            ids.iter().map(share).collect::<Vec<u32>>()
        };
        let boots = world.gear.items.iter().map(|item| item.id);
        let usage = Usage {
            items: shares(&tried.items),
            first: shares(&tried.first),
            second: shares(&tried.second),
            boots: boots
                .filter(|id| !free.contains(id))
                .map(|id| (id, USUAL))
                .collect(),
            ..Usage::default()
        };
        let held = buys(world, &telling(&table, &who, usage), &known).order;
        assert_eq!(held, free, "{who}");
    }
}

/// With the discount on items, Twisted Fate with Lethal Tempo was told to buy nothing at all.
#[test]
fn every_question_comes_back_with_purchases() {
    let Some(world) = world() else { return };
    let tested: Tested = serde_json::from_str(coach::tested::KEPT).expect("the table reads");
    let mut table = shipped();
    table.tested = Some(tested.clone());
    let keystones: Vec<u32> = world
        .gear
        .runes
        .iter()
        .filter(|rune| rune.row == 0)
        .map(|rune| rune.id)
        .collect();
    let mut asked = vec![("TwistedFate".to_string(), Lane::Middle, 8008)];
    for (seed, lane) in [(1, 0), (2, 1), (3, 2), (4, 3), (5, 4)] {
        let (who, known) = drawn(world, seed, lane);
        let lane = known.me.lane.expect("drawn there");
        let runes = &tested.tried(&who, lane).expect("played").runes;
        let each = runes.iter().filter(|id| keystones.contains(id));
        asked.extend(each.map(|&id| (who.clone(), lane, id)));
    }
    for (who, lane, keystone) in asked {
        let mut known = Match {
            me: Seat::at(&who, lane),
            ..Match::default()
        };
        known.me.runes = Some(vec![keystone]);
        let order = buys(world, &table, &known).order;
        assert!(order.len() >= 4, "{who} with {keystone}: {order:?}");
    }
}
