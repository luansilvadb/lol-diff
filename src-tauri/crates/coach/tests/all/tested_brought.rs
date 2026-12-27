//! Whoever brings a keystone gets a build that goes with it, whatever the fights say of most items:
//! asked of every champion with every keystone that leaves many items out, over the table the app
//! ships with.

use coach::tested::{first_ability, keystone, Tested};
use coach::{try_advise, Config, Effort, Lane, Match, Seat, Typical};

use crate::common::mixes::{finished_first, refused};
use crate::common::{holding, shipped, world, World, LANES};

const COMET: u32 = 8229;
const DEATHFIRE: u32 = 8992;

/// The start of a match with this keystone and the rest of the usual page, ranking abilities up in
/// the usual order where that goes with the keystone.
fn bringing(table: &Typical, who: &str, lane: Lane, rune: u32) -> Match {
    let tested = table.tested.as_ref().expect("it goes along");
    let usual = table.build(who, lane).cloned().unwrap_or_default();
    let choices = tested.choices(who, lane);
    let goes = |order: &String| {
        let first = finished_first(order).map(first_ability);
        let apart = choices.map(|choices| &choices.apart);
        first.is_some_and(|id| apart.is_none_or(|apart| apart.goes(id, &[keystone(rune)])))
    };
    let others = usual.runes.iter().skip(1).copied();
    let me = Seat {
        runes: Some(std::iter::once(rune).chain(others).collect()),
        shards: Some(usual.shards.clone()),
        spells: Some(usual.spells.clone()),
        skills: Some(usual.skills).filter(goes),
        ranks: Some([0; 4]),
        items: holding(&[]),
        ..Seat::at(who, lane)
    };
    Match {
        me,
        ..Match::default()
    }
}

/// Both orders of the answer the app would get with this effort go with all that was chosen, and
/// have at least `least` items.
fn goes_with(
    world: &World,
    table: &Typical,
    (who, lane, rune): (&str, Lane, u32),
    effort: &Effort,
    least: usize,
) {
    let tested = table.tested.as_ref().expect("it goes along");
    let known = bringing(table, who, lane, rune);
    let answer = try_advise(&world.sheets, table, &known, effort).expect("a sheet");
    let other = answer.runner_up.map(|(order, _)| order);
    let skills = known.me.skills.clone().unwrap_or_default();
    for order in [Some(answer.order), other].into_iter().flatten() {
        let odd = refused(tested, (who, lane), &order, &[rune], &skills);
        assert_eq!(odd, [], "{who} with {rune}: {order:?}");
        assert!(order.len() >= least, "{who} with {rune}: {order:?}");
    }
}

/// Whoever brings a keystone that leaves out less than this has enough left whatever is cut.
const MANY: usize = 3;

/// The keystones people bring with each champion counted in this lane that leave at least `many`
/// items out.
fn brought<'t>(
    world: &'t World,
    tested: &'t Tested,
    (lane, name): (Lane, &'t str),
    many: usize,
) -> impl Iterator<Item = (&'t String, u32)> + 't {
    let keystones = world.gear.runes.iter().filter(|rune| rune.row == 0);
    let keystones: Vec<u32> = keystones.map(|rune| rune.id).collect();
    let counted = tested.champions.iter();
    let counted = counted.filter_map(move |(who, lanes)| Some((who, lanes.get(name)?)));
    counted.flat_map(move |(who, tried)| {
        let apart = tested.choices(who, lane).map(|choices| &choices.apart.0);
        let out = |rune: u32| {
            let pairs = apart.into_iter().flatten();
            pairs.filter(|pair| pair.1 == keystone(rune)).count()
        };
        let mine = tried.runes.iter().filter(|id| keystones.contains(id));
        let mine: Vec<u32> = mine.copied().filter(|&rune| out(rune) >= many).collect();
        mine.into_iter().map(move |rune| (who, rune))
    })
}

/// Little search: what may be in a build is settled before it, and so is the same with more.
fn glance() -> Effort {
    Effort {
        planner: Config {
            budget: 100,
            candidates: 4,
            boots_candidates: 1,
            finalists: 2,
            ..Config::default()
        },
        ..Effort::default()
    }
}

/// How many were asked about in this lane.
fn every_keystone_decides(lane: usize, many: usize) -> usize {
    let world = world().expect("it fails by itself where a file is missing");
    let table = shipped();
    let tested = table.tested.as_ref().expect("it goes along");
    let (lane, name) = LANES[lane];
    let mut seen = 0;
    for (who, rune) in brought(world, tested, (lane, name), many) {
        // Boots and three items: not every page leaves enough that goes together for more.
        goes_with(world, &table, (who, lane, rune), &glance(), 4);
        seen += 1;
    }
    assert!(seen > 10, "{seen} in {name}");
    seen
}

// A test for each lane: they are over a hundred questions, and run side by side.
#[test]
fn every_keystone_decides_the_build_at_the_top() {
    every_keystone_decides(0, MANY);
}

#[test]
fn every_keystone_decides_the_build_in_the_jungle() {
    every_keystone_decides(1, MANY);
}

#[test]
fn every_keystone_decides_the_build_in_the_middle() {
    every_keystone_decides(2, MANY);
}

#[test]
fn every_keystone_decides_the_build_at_the_bottom() {
    every_keystone_decides(3, MANY);
}

#[test]
fn every_keystone_decides_the_build_of_a_support() {
    every_keystone_decides(4, MANY);
}

/// However few items each leaves out: too long to run every time. The README says how.
#[test]
#[ignore = "some 980 answers: run it in release"]
fn every_keystone_anybody_brings_decides_the_build() {
    let seen: usize = std::thread::scope(|scope| {
        let lanes: Vec<_> = (0..LANES.len())
            .map(|lane| scope.spawn(move || every_keystone_decides(lane, 0)))
            .collect();
        lanes
            .into_iter()
            .map(|lane| lane.join().expect("every build goes with its keystone"))
            .sum()
    });
    println!("{seen} champions, lanes and keystones");
}

/// Most of what Shaco buys is physical, and next to that magic is of little use to him: the items
/// of whoever brings these were cut before anybody asked what goes with them.
#[test]
fn a_build_goes_with_the_keystone_of_the_other_way_to_play() {
    let world = world().expect("it fails by itself where a file is missing");
    let table = shipped();
    for (lane, rune) in [
        (Lane::Jungle, COMET),
        (Lane::Jungle, DEATHFIRE),
        (Lane::Support, COMET),
    ] {
        goes_with(world, &table, ("Shaco", lane, rune), &Effort::default(), 5);
    }
}
