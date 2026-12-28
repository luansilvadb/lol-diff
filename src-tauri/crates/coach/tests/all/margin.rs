//! How often each thing was tried is kept with the lists, which is what a rarer choice is held to.

use std::collections::BTreeMap;

use advisor::handicap;
use coach::tested::{count, usage, Begun, Counted, Kinds, Ranked, Tested, Together, Usage};
use coach::tested::{ALL, KEPT};
use coach::{Match, Seat, Typical};

use crate::common::tries::{all, brings, buys, drawn, often, played};
use crate::common::{shipped, world, World, LANES};

const MATCHES: u32 = 10_000;
const BOOTS: [u32; 3] = [3006, 3009, 3020];
const KEYSTONES: [u32; 2] = [8112, 8128];

fn times(all: &[(u32, u32)]) -> BTreeMap<u32, u32> {
    all.iter().copied().collect()
}

/// Ahri in the middle, with what was tried of her there.
fn counted() -> Counted {
    let of = (
        MATCHES,
        times(&[(1, 5_000), (2, 100), (3, 9_000), (3006, 2_000)]),
        times(&[(8112, 6_000), (8128, 100), (8226, 3_000)]),
        times(&[(4, 9_900), (14, 5_000)]),
        times(&[(1, 4_000), (2, 100)]),
        times(&[(3, 3_000)]),
    );
    Counted::from([("Ahri|MIDDLE".to_string(), of)])
}

fn shares() -> (Tested, Usage) {
    let counted = counted();
    let table = count(&counted, &Together::new(), &[1, 2, 3, 4], &BOOTS);
    let kinds = Kinds {
        keystones: &KEYSTONES,
        boots: &BOOTS,
    };
    let mut found = usage(&table, (&counted, &Ranked::new(), &Begun::new()), kinds);
    let lanes = found.remove("Ahri").expect("she was counted");
    let middle = lanes.get("MIDDLE").expect("a lane of its own").clone();
    assert_eq!(Some(&middle), lanes.get("ALL"), "only one lane was counted");
    (table, middle)
}

#[test]
fn how_often_each_thing_was_tried_is_told_in_thousandths_and_in_the_order_of_the_lists() {
    let (table, middle) = shares();
    let tried = &table.champions["Ahri"]["MIDDLE"];
    assert_eq!(tried.items, [1, 2, 3]);
    assert_eq!(middle.items, [500, 10, 900]);
    assert_eq!(tried.first, [1, 2]);
    assert_eq!(middle.first, [400, 10]);
    assert_eq!(middle.second, [300]);
    assert_eq!(middle.boots, times(&[(3006, 200)]));
    assert_eq!(middle.keystones, times(&[(8112, 600), (8128, 10)]));
    assert_eq!(middle.spells, times(&[(4, 990), (14, 500)]));
}

#[test]
fn a_table_from_before_the_shares_still_reads_and_holds_nothing_against_anything() {
    let (table, _) = shares();
    assert!(table.usage.is_empty());
    let text = serde_json::to_string(&table).expect("a table is JSON");
    assert!(!text.contains("\"usage\""), "nothing to say of it");
    let read: Tested = serde_json::from_str(&text).expect("the table reads");
    assert_eq!(read, table);
}

#[test]
fn the_shares_are_written_and_read_back_as_they_were() {
    let (table, middle) = shares();
    let lanes = BTreeMap::from([("MIDDLE".to_string(), middle)]);
    let table = Tested {
        usage: BTreeMap::from([("Ahri".to_string(), lanes)]),
        ..table
    };
    let text = serde_json::to_string(&table).expect("a table is JSON");
    let read: Tested = serde_json::from_str(&text).expect("the table reads");
    assert_eq!(read, table);
}

#[test]
fn the_table_kept_with_the_code_tells_how_often_for_all_it_lists() {
    let table: Tested = serde_json::from_str(KEPT).expect("the table reads");
    let mut seen = 0;
    for (champion, lanes) in &table.champions {
        for (lane, tried) in lanes {
            let shares = &table.usage[champion][lane];
            let whole = shares.items.len() == tried.items.len()
                && shares.first.len() == tried.first.len()
                && shares.second.len() == tried.second.len();
            assert!(whole, "{champion} {lane}");
            let listed = shares.items.iter().chain(&shares.first).chain(&shares.second);
            assert!(
                listed.clone().all(|share| (10..=1000).contains(share)),
                "{champion} {lane}: below what it takes to be listed"
            );
            seen += 1;
        }
    }
    assert!(seen > 400, "{seen} lists");
}

/// `table` with `common` in nearly every match of `who`, and every other keystone in one in a
/// hundred.
fn mostly(world: &World, table: &Typical, who: &str, common: u32) -> Typical {
    let keystones = world.gear.runes.iter().filter(|rune| rune.row == 0);
    let share = |id: u32| if id == common { 990 } else { 10 };
    let usage = Usage {
        keystones: keystones.map(|rune| (rune.id, share(rune.id))).collect(),
        ..Usage::default()
    };
    let lanes = BTreeMap::from([(ALL.to_string(), usage)]);
    let mut table = table.clone();
    if let Some(tested) = &mut table.tested {
        tested.usage = BTreeMap::from([(who.to_string(), lanes)]);
    }
    table
}

#[test]
fn a_keystone_hardly_anybody_brings_has_to_be_far_enough_ahead() {
    let Some(world) = world() else { return };
    let cost = handicap(990.0, 10.0);
    let mut told = 0;
    for seed in 0..10 {
        let (who, known) = drawn(world, seed, (seed % 5) as usize);
        let table = played(world, &who, &all(world), &[], &often);
        let free = brings(world, &table, &known);
        let Some((second, behind)) = free.second else {
            continue;
        };
        if (behind - cost).abs() < 0.02 {
            continue;
        }
        let common = second.runes[0];
        let held = brings(world, &mostly(world, &table, &who, common), &known);
        let expected = if behind < cost {
            common
        } else {
            free.page.runes[0]
        };
        assert_eq!(held.page.runes[0], expected, "{who}: {behind} behind {cost}");
        told += 1;
    }
    assert!(told > 5, "{told} told apart");
}

const ANTI_HEAL: [u32; 4] = [3033, 3075, 3165, 6609];
/// Who heals a lot, one for each lane from the top one down.
const HEALERS: [&str; 5] = ["Aatrox", "Warwick", "Vladimir", "Samira", "Soraka"];

#[test]
fn anti_heal_still_gets_in_against_a_team_that_heals_a_lot() {
    let Some(world) = world() else { return };
    let mut table = shipped();
    table.tested = Some(serde_json::from_str(KEPT).expect("the table reads"));
    let anti_heal = |known: &Match| {
        let order = buys(world, &table, known).order;
        order.iter().any(|id| ANTI_HEAL.contains(id))
    };
    let healers = HEALERS.iter().zip(LANES);
    let healers: Vec<Seat> = healers.map(|(who, (lane, _))| Seat::at(who, lane)).collect();
    let profiles = table.builds.iter().flat_map(|(who, lanes)| {
        let lanes = lanes.keys();
        lanes.map(move |lane| (who, lane))
    });
    // One profile in ten, whoever comes out.
    let turned = profiles.skip(1).step_by(10).filter(|&(who, name)| {
        let lane = LANES.iter().find(|(_, lane)| lane == name);
        let (lane, _) = lane.expect("a lane of the game");
        let alone = Match {
            me: Seat::at(who, *lane),
            ..Match::default()
        };
        let healed = Match {
            enemies: healers.clone(),
            ..alone.clone()
        };
        anti_heal(&healed) && !anti_heal(&alone)
    });
    let turned = turned.count();
    assert!(turned >= 2, "{turned} take it up against healing");
}
