//! Where `coach follow` says the engine says too much or too little: each item against what else
//! there was in the same decision, the matches won counted in every purchase there is, and an answer
//! only where it holds once all the things are counted.

use coach::draft::Strength;
use coach::follow::{
    excesses, surviving, Brought, Compared, Excess, Excesses, Kind, Made, Report, Teller, Told,
};
use coach::matches::Class;
use serde_json::Value;

use crate::common::decided::{decisions, told, World, OTHER, SEED, USUAL};

const NEITHER: World = World {
    worth: 0.0,
    lead: 5.0,
    greedy: 0.0,
};
const BETTER: World = World {
    worth: 20.0,
    ..NEITHER
};

fn kinds(id: u32) -> Vec<Kind> {
    vec![if id == OTHER {
        Kind::Spellblade
    } else {
        Kind::Plain
    }]
}

fn thing(found: &Excesses, id: u32) -> &Excess {
    let found = found.things.iter().find(|one| one.id == id);
    found.expect("it is listed")
}

#[test]
fn an_item_only_bought_where_all_is_worth_less_is_not_said_to_be_worse() {
    // The engine holds the two alike in every match; the other one is only bought where both are
    // worth half.
    let mut all = told(&decisions(NEITHER, 4000, 1), |_, _| OTHER, 0.0);
    for one in &mut all {
        let level = if one.pick == OTHER { 5.0 } else { 10.0 };
        one.worth = vec![(USUAL, level), (OTHER, level)];
    }
    let found = excesses(Compared::items(&all, &all), 10.0, 200, kinds);
    assert_eq!(thing(&found, OTHER).said, 0.0, "{found:?}");
    assert_eq!(thing(&found, USUAL).said, 0.0, "{found:?}");
    assert!(found.kinds.iter().all(|one| one.said == 0.0), "{found:?}");
}

/// Purchases as they are kept of every match there is, with nothing of the engine.
fn bought(world: World, count: usize) -> Vec<Told> {
    let all = decisions(world, count, 2);
    let strength = Strength::default();
    let mut teller = Teller::new(&strength, SEED);
    let made = Made::of(&all, SEED);
    let one = |one| teller.bought(one, Class::default(), &made);
    all.iter().map(one).collect()
}

#[test]
fn matches_won_are_counted_in_every_purchase_and_the_rest_in_those_asked_about() {
    let asked = told(&decisions(BETTER, 8000, 2)[..900], |_, _| OTHER, 2.0);
    let every = bought(BETTER, 8000);
    let when = ("2026-01-31".to_string(), "16.24".to_string());
    let brought = Brought::default();
    let report = Report::new(when, (&asked, &every), &brought, (&kinds, &kinds));
    let table = serde_json::to_value(report).expect("a report is JSON");
    let things = table["items"]["excess"]["things"].as_array();
    let other = things.and_then(|all| all.iter().find(|one| one["id"] == OTHER));
    let other: &Value = other.expect("it is listed");
    let times = every.iter().filter(|one| one.pick == OTHER).count();
    assert_eq!(other["taken"], times, "{other}");
    assert_eq!(other["wins"]["matches"], 8000, "{other}");
    let (mean, margin) = (&other["wins"]["mean"], &other["wins"]["margin"]);
    assert!((mean.as_f64().unwrap() - 20.0).abs() < 4.0, "{other}");
    assert!(margin.as_f64().unwrap() < 3.0, "{other}");
    assert_eq!(other["said"], 2.0, "{other}");
    let kinds = table["items"]["excess"]["kinds"].as_array();
    let blade = kinds.and_then(|all| all.iter().find(|one| one["kinds"][0] == "spellblade"));
    assert_eq!(blade.expect("a line")["wins"]["matches"], times, "{table}");
    // What the Progress tab is made of is still of those asked about.
    assert_eq!(table["total"]["matches"], 900);
    assert_eq!(table["matches"], 900);
}

#[test]
fn only_what_holds_once_all_are_counted_is_answered() {
    // 2.2 standard errors are beyond chance for one thing looked at, not for the best of twenty.
    let mut z = vec![0.1; 20];
    (z[0], z[1]) = (5.0, -2.2);
    let held = surviving(&z);
    assert!(held[0] && !held[1], "{held:?}");
    assert_eq!(held.iter().filter(|&&one| one).count(), 1);
    // Ten of twenty at 2.6 hold each other up, though none would by itself among twenty.
    let z: Vec<f64> = (0..20)
        .map(|n| if n % 2 == 0 { 2.6 } else { 0.0 })
        .collect();
    let held = surviving(&z);
    assert!(held.iter().zip(&z).all(|(&held, &z)| held == (z > 0.0)));
    assert!(surviving(&[]).is_empty());

    let greedy = World {
        worth: 0.0,
        lead: 12.0,
        greedy: 10.0,
    };
    let all = told(&decisions(greedy, 8000, 8), |_, _| OTHER, 2.0);
    let found = excesses(Compared::items(&all, &all), 10.0, 200, kinds);
    assert!(thing(&found, OTHER).holds, "{found:?}");
    let all = told(&decisions(BETTER, 8000, 9), |_, _| OTHER, 2.0);
    let right = excesses(Compared::items(&all, &all), 10.0, 200, kinds);
    assert!(right.things.iter().all(|one| !one.holds), "{right:?}");
}

#[test]
fn what_holds_is_listed_first_and_never_cut() {
    let one = |id, over, holds| Excess {
        id,
        over,
        holds,
        ..Excess::default()
    };
    let all = Excesses {
        things: vec![
            one(1, 4.0, false),
            one(2, 3.0, false),
            one(3, 1.0, true),
            one(4, -1.0, true),
            one(5, -3.0, false),
        ],
        ..Excesses::default()
    };
    let listed = |too_much, rows| -> Vec<u32> {
        let listed = all.listed(too_much, rows).into_iter();
        listed.map(|one| one.id).collect()
    };
    assert_eq!(listed(true, 2), [3, 1]);
    assert_eq!(listed(true, 0), [3]);
    assert_eq!(listed(false, 1), [4]);
    assert_eq!(listed(false, 5), [4, 5]);
}
