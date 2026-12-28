//! Making the table: from another one, stopped halfway, and with sheets no fight can be run with.
//! With five champions in the game it takes seconds.

mod common;

use coach::tested::{Tested, Tried};
use coach::{generate, generate_from, Build, Making, Problem, Stop, Tied, Typical};
use common::tries::{all, apart, boots, but, finished, large, tested};
use common::{kits, played, world, World, LANES};
use fighters::Sheets;
use gamedata::Champion;

/// One champion of each lane.
fn five(world: &World) -> Vec<Champion> {
    let mut all: Vec<Champion> = Vec::new();
    for (_, lane) in LANES {
        let new = |c: &Champion| all.iter().all(|known| known.id != c.id);
        let ids = played(world, lane, new);
        let one = world.champions.iter().find(|c| Some(&c.id) == ids.first());
        let mut one = one.expect("somebody plays it").clone();
        if let Some(rates) = &mut one.position_rates {
            rates.retain(|at, _| at == lane);
        }
        all.push(one);
    }
    all
}

/// `rounds` after the one against bare champions.
fn making(rounds: usize, before: Option<&Typical>) -> Making<'_> {
    Making {
        threads: 6,
        rounds,
        before,
        tested: None,
        stop: Stop::default(),
    }
}

fn sheets(world: &World, champions: &[Champion]) -> Sheets {
    let kits = kits().expect("read before");
    Sheets::new(champions, kits, world.gear.clone())
}

#[test]
fn a_table_is_made_from_the_one_before() {
    let Some(world) = world() else { return };
    let sheets = sheets(world, &five(world));
    let quiet = &mut |_| {};
    let first = generate_from(&sheets, &world.gear, &making(0, None), quiet).expect("a table");
    assert_eq!(first.table.builds.len(), 5);
    assert_eq!(first.changes.len(), 5, "every build is new");
    assert!(first.changes.iter().all(|change| change.before.is_none()));
    assert_eq!(first.refused, []);
    let other = generate(&sheets, &world.gear, None, 2, 0, quiet);
    assert_eq!(first.table, other, "on any number of threads");

    // Somebody's first item is gone from the game, and somebody else is.
    let mut before = first.table.clone();
    let gone = 99_999;
    let hurt = first.changes[0].champion.clone();
    let lanes = before.builds.get_mut(&hurt).expect("in the table");
    lanes.values_mut().next().expect("in a lane").order[0] = gone;
    let lanes = lanes.clone();
    before.builds.insert("nobody".to_string(), lanes);
    let second = generate_from(&sheets, &world.gear, &making(0, Some(&before)), quiet);
    let second = second.expect("a table");
    assert_eq!(
        second.changes.len(),
        2,
        "the rest stays: {:?}",
        second.changes
    );
    let of = |who: &str| second.changes.iter().find(|change| change.champion == who);
    let change = of(&hurt).expect("it cannot be the same");
    let (old, new) = (change.before.as_ref(), change.after.as_ref());
    assert_eq!(old.map(|build| build.order[0]), Some(gone));
    assert!(new.is_some_and(|build| !build.order.is_empty() && !build.order.contains(&gone)));
    assert_eq!(
        of("nobody").map(|change| change.after.is_none()),
        Some(true)
    );
    assert!(!second.table.builds.contains_key("nobody"));
}

const SMITE: u32 = 11;

/// Everybody tried all there is but the first finished item, the boots, the keystone and the second
/// spell each of `builds` has, and its second item only at other places and never with the third.
fn all_but_the_first(world: &World, builds: &Typical) -> Tested {
    let mut table = Tested::default();
    for (champion, lanes) in &builds.builds {
        let all = all(world);
        let build = lanes.values().next().expect("in a lane");
        let items = large(world, &build.order);
        let first = [&items[..1], build.runes.get(..1).unwrap_or(&[])].concat();
        let worn = boots(world);
        let worn = worn.into_iter().filter(|id| build.order.contains(id));
        // But Smite: nobody goes to the jungle without it.
        let second = build.spells.iter().skip(1).filter(|&&id| id != SMITE);
        let second: Vec<u32> = second.copied().collect();
        let tried = Tried {
            items: but(&all.items, &first),
            first: but(&all.items, &first),
            second: but(&all.items, &items[1..2]),
            unworn: worn.collect(),
            runes: but(&all.runes, &first),
            spells: but(&all.spells, &second),
            apart: apart(&[(items[1], items[2])]),
        };
        table.champions.extend(tested(champion, tried));
    }
    table
}

/// `rounds` with the rule, from a table made without it.
fn keeps_to_what_was_tried(rounds: usize) {
    let Some(world) = world() else { return };
    let sheets = sheets(world, &five(world));
    let quiet = &mut |_| {};
    let free = generate(&sheets, &world.gear, None, 6, rounds, quiet);
    let rule = all_but_the_first(world, &free);
    let making = Making {
        tested: Some(&rule),
        ..making(rounds, Some(&free))
    };
    let made = generate_from(&sheets, &world.gear, &making, quiet).expect("a table");
    assert_eq!(made.table.tested.as_ref(), Some(&rule), "it goes along");
    let (finished, builds) = (finished(world), made.table.builds.iter());
    for (champion, lanes) in builds {
        let tried = &rule.champions[champion]["ALL"];
        let right = |order: &Vec<u32>| {
            let items = large(world, order);
            let mut each = order.iter();
            each.all(|id| !finished.contains(id) || tried.items.contains(id))
                && !order.iter().any(|id| tried.unworn.contains(id))
                && order.iter().all(|&id| tried.apart.goes(id, order))
                && tried.first.contains(&items[0])
                && tried.second.contains(&items[1])
        };
        let kept = |build: &Build| {
            let mut ties = build.ties.iter();
            right(&build.order)
                && ties.all(|tied| right(&tied.order))
                && build.runes.iter().all(|id| tried.runes.contains(id))
                && build.spells.iter().all(|id| tried.spells.contains(id))
        };
        assert!(lanes.values().all(kept), "{champion}: {lanes:?}");
    }
}

#[test]
fn the_items_of_a_table_are_all_tried() {
    keeps_to_what_was_tried(0);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "minutes without optimisation")]
fn the_runes_and_spells_of_a_table_are_all_tried() {
    keeps_to_what_was_tried(1);
}

/// Runes, spells and abilities come with the rounds, and it takes all of them to settle.
#[test]
#[cfg_attr(debug_assertions, ignore = "minutes without optimisation")]
fn a_table_begun_from_itself_does_not_move() {
    let Some(world) = world() else { return };
    let sheets = sheets(world, &five(world));
    let quiet = &mut |_| {};
    let first = generate_from(&sheets, &world.gear, &making(6, None), quiet).expect("a table");
    let whole = |build: &coach::Build| build.runes.len() == 6 && build.skills.len() == 18;
    let mut builds = first.table.builds.values().flat_map(|lanes| lanes.values());
    assert!(builds.all(whole));
    let again = generate_from(&sheets, &world.gear, &making(1, Some(&first.table)), quiet);
    let changes = again.expect("a table").changes;
    assert_eq!(changes, []);
}

/// Rounds are fought against the orders alone, ties being filled in at the end: those the table
/// before came with must not be fought against either, or one begun from itself moves.
#[test]
fn the_ties_of_the_table_before_are_not_fought_against() {
    let Some(world) = world() else { return };
    let sheets = sheets(world, &five(world));
    let quiet = &mut |_| {};
    let first = generate_from(&sheets, &world.gear, &making(0, None), quiet).expect("a table");
    let mut tied = first.table.clone();
    // Everybody would hold nothing, were their ties fought against.
    for build in tied.builds.values_mut().flat_map(|lanes| lanes.values_mut()) {
        build.ties = vec![Tied { order: Vec::new(), share: 1.0 }];
    }
    let mut from = |before| {
        let made = generate_from(&sheets, &world.gear, &making(0, Some(before)), quiet);
        made.expect("a table").table
    };
    assert_eq!(from(&tied), from(&first.table));
}

#[test]
fn a_table_nobody_waits_for_is_not_made() {
    let Some(world) = world() else { return };
    let sheets = sheets(world, &five(world));
    let making = making(1, None);
    let mut rounds = 0;
    // Pulled as soon as the first round is told of.
    let made = generate_from(&sheets, &world.gear, &making, &mut |_| {
        rounds += 1;
        making.stop.pull();
    });
    assert_eq!((made.err(), rounds), (Some(Problem::Stopped), 1));
}
