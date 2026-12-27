//! A match begins, as it goes on, only with what real players have tried with the champion: the
//! first purchase and the three stat shards together.

mod common;

use std::collections::BTreeMap;

use coach::tested::{ByLane, Outset, Tested, ALL, KEPT};
use coach::{Lane, Match, Seat, Typical};
use common::rules::SHARDS;
use common::tries::{brings, but, buys, drawn};
use common::{world, World, LANES};
use gamedata::gear::Category;

const ATLAS: u32 = 3865;
/// Gold there is to begin with.
const BEGINNING: u32 = 500;
/// Without optimisation each champion takes a second, and one in this many has to do.
const EVERY: usize = if cfg!(debug_assertions) { 6 } else { 1 };

/// Without those that recipes are made of, as Long Sword, and those that no match begins with the
/// gold for: nobody is ever told to begin with either.
fn of(world: &World, category: Category) -> Vec<u32> {
    let items = world.gear.items.iter();
    let items = items.filter(|item| item.category == category);
    let items = items.filter(|item| item.into.is_empty() && item.price <= BEGINNING);
    items.map(|item| item.id).collect()
}

fn table(outset: ByLane<Outset>) -> Typical {
    let tested = Tested {
        outset,
        ..Tested::default()
    };
    Typical {
        tested: Some(tested),
        ..Typical::default()
    }
}

/// `who` was seen to begin like this, and nothing else is known.
fn begins(who: &str, items: &[u32], shards: &[[u32; 3]]) -> Typical {
    let outset = Outset {
        items: items.to_vec(),
        shards: shards.to_vec(),
    };
    let lanes = BTreeMap::from([(ALL.to_string(), outset)]);
    table(BTreeMap::from([(who.to_string(), lanes)]))
}

/// The first purchase of a match.
fn start(world: &World, table: &Typical, known: &Match) -> u32 {
    let bought = buys(world, table, known).buy_now.buy;
    *bought.first().expect("there is gold to begin with")
}

fn three(shards: &[u32]) -> [u32; 3] {
    shards.try_into().expect("three shards")
}

#[test]
fn a_starting_item_nobody_tried_is_not_recommended() {
    let Some(world) = world() else { return };
    for (lane, category) in [
        (0, Category::Starter),
        (2, Category::Starter),
        (1, Category::Jungle),
    ] {
        let (who, known) = drawn(world, 31, lane);
        let all = of(world, category);
        let free = start(world, &world.typical, &known);
        assert!(all.contains(&free), "{who}: {free}");
        let tried = but(&all, &[free]);
        let other = start(world, &begins(&who, &tried, &[]), &known);
        assert!(tried.contains(&other), "{who}: {other}");
        // The only one there is, whatever the fights say of it.
        for &only in &tried {
            assert_eq!(
                start(world, &begins(&who, &[only], &[]), &known),
                only,
                "{who}"
            );
        }
    }
}

/// No count has the item a support is given, and none of what was counted could take its place.
#[test]
fn whoever_was_not_seen_to_buy_the_item_of_the_lane_still_begins_with_it() {
    let Some(world) = world() else { return };
    let lines = of(world, Category::Starter);
    let (who, known) = drawn(world, 32, 4);
    assert_eq!(
        start(world, &begins(&who, &lines, &[]), &known),
        ATLAS,
        "{who}"
    );
    let (who, known) = drawn(world, 32, 1);
    let pet = start(world, &begins(&who, &lines, &[]), &known);
    assert!(of(world, Category::Jungle).contains(&pet), "{who}: {pet}");
}

#[test]
fn three_shards_never_tried_together_are_not_recommended_nor_told_as_the_second() {
    let Some(world) = world() else { return };
    let [first, second, third] = SHARDS;
    let two = first.iter().flat_map(|&a| second.map(|b| (a, b)));
    let all: Vec<[u32; 3]> = two.flat_map(|(a, b)| third.map(|c| [a, b, c])).collect();
    for (seed, lane) in [(33, 0), (34, 2)] {
        let (who, known) = drawn(world, seed, lane);
        let free = three(&brings(world, &world.typical, &known).page.shards);
        // Each of its shards is still tried, with others.
        let others = all.iter().copied().filter(|&one| one != free);
        let near =
            others.filter(|one| one.iter().zip(free).filter(|(a, b)| **a == *b).count() == 1);
        let tried: Vec<[u32; 3]> = near.collect();
        let advice = brings(world, &begins(&who, &[], &tried), &known);
        let second = advice.second.map(|(page, _)| page);
        for page in [Some(advice.page), second].into_iter().flatten() {
            assert!(tried.contains(&three(&page.shards)), "{who}: {page:?}");
        }
    }
}

#[test]
fn a_champion_without_data_begins_as_the_fights_say() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 35, 2);
    let somebody = begins("Somebody", &[1054], &[[5005, 5010, 5013]]);
    let free = start(world, &world.typical, &known);
    assert_eq!(start(world, &somebody, &known), free, "{who}");
    let shards = |table: &Typical| brings(world, table, &known).page.shards;
    assert_eq!(shards(&somebody), shards(&world.typical), "{who}");
}

/// Each in every lane it is counted in, by the table kept with the code.
#[test]
fn every_champion_of_the_table_begins_with_what_was_tried_with_it() {
    let Some(world) = world() else { return };
    let kept: Tested = serde_json::from_str(KEPT).expect("the table reads");
    assert!(kept.champions.keys().eq(kept.outset.keys()));
    let table = table(kept.outset.clone());
    let [lines, pets] = [Category::Starter, Category::Jungle].map(|kind| of(world, kind));
    let mut seen = 0;
    for (who, lanes) in &kept.outset {
        for outset in lanes.values() {
            assert!(!outset.shards.is_empty(), "{who}");
            for three in &outset.shards {
                let mut rows = three.iter().zip(SHARDS);
                assert!(rows.all(|(id, row)| row.contains(id)), "{who}: {three:?}");
            }
        }
        for (lane, name) in LANES
            .into_iter()
            .filter(|(_, name)| lanes.contains_key(*name))
        {
            let mine = if lane == Lane::Jungle { &pets } else { &lines };
            let tried = |id: &u32| lanes[name].items.contains(id);
            assert!(
                lane == Lane::Support || mine.iter().any(tried),
                "{who} {name}"
            );
            seen += 1;
            if seen % EVERY != 0 {
                continue;
            }
            let known = Match {
                me: Seat::at(who, lane),
                ..Match::default()
            };
            let first = start(world, &table, &known);
            let right = if lane == Lane::Support {
                first == ATLAS
            } else {
                tried(&first)
            };
            assert!(right, "{who} {name}: {first}");
        }
    }
    assert!(seen > 150, "{seen} lanes");
}
