//! Whoever brings a keystone gets a build that goes with it, whatever the fights say of most items:
//! asked of every champion with every keystone that leaves many items out, over the table the app
//! ships with.

mod common;

use coach::tested::{first_ability, keystone, Tested};
use coach::{choices_let_go, try_advise, try_advise_perks, Effort, Lane, Match, Seat, Typical};
use common::mixes::{finished_first, refused};
use common::{holding, world, World, LANES};

const COMET: u32 = 8229;
const DEATHFIRE: u32 = 8992;

fn shipped() -> Option<Typical> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../resources/data/typical.json"
    );
    let text = std::fs::read_to_string(path).ok()?;
    Some(serde_json::from_str(&text).expect("the table reads"))
}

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

/// Whoever brings a keystone that leaves out less than this has enough left whatever is cut.
const MANY: usize = 3;

/// The keystones people bring with each champion counted in this lane that leave many items out.
fn brought<'t>(
    world: &'t World,
    tested: &'t Tested,
    (lane, name): (Lane, &'t str),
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
        let mine: Vec<u32> = mine.copied().filter(|&rune| out(rune) >= MANY).collect();
        mine.into_iter().map(move |rune| (who, rune))
    })
}

fn every_keystone_decides(lane: usize) {
    let (Some(world), Some(table)) = (world(), shipped()) else {
        return;
    };
    let (lane, name) = LANES[lane];
    let tested = table.tested.as_ref().expect("it goes along");
    let mut seen = 0;
    for (who, rune) in brought(world, tested, (lane, name)) {
        let known = bringing(&table, who, lane, rune);
        let gone = choices_let_go(&world.sheets, &table, &known, &Effort::default());
        assert_eq!(gone, Some(0), "{who} {name} with {rune}");
        seen += 1;
    }
    assert!(seen > 10, "{seen} in {name}");
}

// A test for each lane: they are over a hundred questions, and run side by side.
#[test]
fn every_keystone_decides_the_build_at_the_top() {
    every_keystone_decides(0);
}

#[test]
fn every_keystone_decides_the_build_in_the_jungle() {
    every_keystone_decides(1);
}

#[test]
fn every_keystone_decides_the_build_in_the_middle() {
    every_keystone_decides(2);
}

#[test]
fn every_keystone_decides_the_build_at_the_bottom() {
    every_keystone_decides(3);
}

#[test]
fn every_keystone_decides_the_build_of_a_support() {
    every_keystone_decides(4);
}

/// Most of what Shaco buys is physical, and next to that magic is of little use to him: the items
/// of whoever brings these were cut before anybody asked what goes with them.
#[test]
fn a_build_goes_with_the_keystone_of_the_other_way_to_play() {
    let (Some(world), Some(table)) = (world(), shipped()) else {
        return;
    };
    let tested = table.tested.as_ref().expect("it goes along");
    for (lane, rune) in [
        (Lane::Jungle, COMET),
        (Lane::Jungle, DEATHFIRE),
        (Lane::Support, COMET),
    ] {
        let known = bringing(&table, "Shaco", lane, rune);
        let answer = try_advise(&world.sheets, &table, &known, &Effort::default());
        let answer = answer.expect("a sheet");
        let other = answer.runner_up.map(|(order, _)| order);
        let skills = known.me.skills.clone().unwrap_or_default();
        for order in [Some(answer.order), other].into_iter().flatten() {
            let odd = refused(tested, ("Shaco", lane), &order, &[rune], &skills);
            assert_eq!(odd, [], "{rune}: {order:?}");
            assert!(order.len() >= 5, "{rune}: {order:?}");
        }
    }
}

/// The best pages of these two ask for a build each. The time an answer takes goes by the machine,
/// and by the questions asked, which are the same on any.
#[test]
fn a_page_that_needs_two_builds_takes_little_more_than_one() {
    const MOST: usize = 4_500;
    let (Some(world), Some(table)) = (world(), shipped()) else {
        return;
    };
    for (who, lane) in [("Quinn", Lane::Top), ("Udyr", Lane::Jungle)] {
        let known = Match {
            me: Seat::at(who, lane),
            ..Match::default()
        };
        let page = try_advise_perks(&world.sheets, &table, &known, &Effort::default());
        let calls = page.expect("a sheet").calls;
        assert!(calls < MOST, "{calls} questions for {who}");
    }
}
