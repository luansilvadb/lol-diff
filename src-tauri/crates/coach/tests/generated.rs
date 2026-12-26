//! Making the table: from another one, stopped halfway, and with sheets no fight can be run with.
//! With five champions in the game it takes seconds.

mod common;

use coach::{generate, generate_from, Making, Problem, Stop, Typical};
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
    let other = generate(&sheets, &world.gear, 2, 0, quiet);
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
