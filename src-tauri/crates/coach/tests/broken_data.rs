//! Tables and sheets with nonsense in them: an answer comes back all the same.

mod common;

use std::collections::BTreeMap;

use advisor::Apart;
use coach::tested::{Tested, Tried, ALL};
use coach::{Build, Extra, Match, Tied, Typical};
use common::ask::{ask, drawn, least};
use common::{holding, world, World};
use fighters::Sheets;
use gamedata::gear::{Growth, ItemSheet};

fn broken_table(world: &World) -> Typical {
    let build = Build {
        start: vec![0, 9],
        order: vec![0, 3078, 3078, 1001],
        runes: vec![1],
        shards: Vec::new(),
        spells: vec![0; 5],
        skills: "XQQQQQQQQQQQQQQQQQQQQQQQQQ".to_string(),
        ties: vec![Tied {
            order: vec![7],
            share: f64::NAN,
        }],
    };
    let lanes = ["TOP", "NOWHERE"].map(|lane| (lane.to_string(), build.clone()));
    let lanes = BTreeMap::from(lanes);
    let tried = Tried {
        items: vec![0, 9],
        first: vec![9, 1001],
        second: vec![0],
        runes: vec![1],
        spells: vec![0],
        unworn: vec![0, 3006, 3078],
        apart: Apart([(0, 9), (0, 0), (9, 3078), (3078, 9)].into()),
    };
    let tried = BTreeMap::from([(ALL.to_string(), tried)]);
    let all = world.champions.iter();
    let tested = Tested {
        new: vec![0, 3078],
        champions: all.clone().map(|c| (c.id.clone(), tried.clone())).collect(),
        ..Tested::default()
    };
    let one = |champion: &str, share: f64| Extra {
        champion: champion.to_string(),
        share,
    };
    Typical {
        patch: String::new(),
        cast: BTreeMap::from([
            ("TOP".to_string(), vec![one("nobody", 0.0)]),
            ("MIDDLE".to_string(), vec![one("Ahri", f64::NAN)]),
            ("BOTTOM".to_string(), vec![one("Jinx", -1.0)]),
        ]),
        builds: all.map(|c| (c.id.clone(), lanes.clone())).collect(),
        ranks: BTreeMap::from([("Ahri".to_string(), Vec::new())]),
        deadly: Some([[0.0; 3]; 3]),
        tested: Some(tested),
    }
}

#[test]
fn a_broken_table_brings_nothing_down() {
    let Some(world) = world() else { return };
    let known = drawn(world);
    let alone = Match {
        me: known.me.clone(),
        ..Match::default()
    };
    for known in [known, alone] {
        let said = ask(&world.sheets, &broken_table(world), &known, &least());
        assert_eq!(said, [None; 4]);
    }
}

/// Recipes and transformations that go round in circles, and prices of nothing.
#[test]
fn items_that_go_round_in_circles_come_to_an_end() {
    let Some(world) = world() else { return };
    let circle = |id: u32, other: u32| ItemSheet {
        id,
        name: format!("circle {id}"),
        price: 0,
        from: vec![other, id],
        growth: vec![Growth {
            becomes: Some(other),
            ..Growth::default()
        }],
        ..ItemSheet::default()
    };
    let mut gear = world.gear.clone();
    gear.items.extend([circle(1, 2), circle(2, 1)]);
    for item in &mut gear.items {
        if item.id == 3078 {
            item.from.push(1);
        }
    }
    let kits = common::kits().expect("read before");
    let sheets = Sheets::new(&world.champions, kits, gear);
    let mut known = drawn(world);
    known.me.items = holding(&[1, 2, 3078]);
    assert_eq!(ask(&sheets, &world.typical, &known, &least()), [None; 4]);
}
