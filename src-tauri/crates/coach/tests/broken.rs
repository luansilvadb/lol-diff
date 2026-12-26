//! Whatever comes in, something comes back: the app has no way to survive a panic.

mod common;

use std::collections::BTreeMap;

use coach::{try_advise, why_all, Effort, Extra, Item, Lane, Match, Problem, Seat, Stop, Typical};
use common::ask::{ask, drawn, least};
use common::{effort, kits, world, LANES};
use fighters::Sheets;

const BAD: [f64; 4] = [f64::NAN, f64::INFINITY, -5.0, 1e12];

fn broken_seat(champion: &str, bad: f64) -> Seat {
    let item = |id: u32| Item {
        id,
        since: Some(bad),
    };
    Seat {
        champion: Some(champion.to_string()),
        level: Some(255),
        items: Some((0..12).map(item).chain([item(3078), item(3078)]).collect()),
        earned: Some(bad),
        score: Some([u32::MAX; 3]),
        runes: Some(vec![0, 8010, 8010, 8010, 1, 2, 3, 4, 5]),
        shards: Some(vec![9; 9]),
        spells: Some(vec![4]),
        ranks: Some([255; 4]),
        counters: BTreeMap::from([("stacks".to_string(), bad)]),
        ..Seat::default()
    }
}

#[test]
fn numbers_that_make_no_sense_bring_nothing_down() {
    let Some(world) = world() else { return };
    let usual = drawn(world);
    let me = usual.me.champion.clone().expect("somebody");
    let answer = try_advise(&world.sheets, &world.typical, &usual, &least()).expect("an answer");
    for bad in BAD {
        let mut previous = answer.previous.clone();
        previous.minute = bad;
        previous.earned = bad;
        previous.order = vec![0, 1, 2];
        let known = Match {
            minute: bad,
            me: broken_seat(&me, bad),
            allies: vec![broken_seat("nobody", bad); 7],
            enemies: vec![broken_seat(&me, bad); 9],
            gold: Some(bad),
            towers_down: Some(u32::MAX),
            in_base: true,
            last_purchase: Some(bad),
            previous: Some(previous),
        };
        let said = ask(&world.sheets, &world.typical, &known, &least());
        assert_eq!(said, [None; 4], "{bad}");
    }
}

#[test]
fn a_champion_nobody_knows_is_a_problem_and_not_a_fall() {
    let Some(world) = world() else { return };
    let nobody = Match {
        me: Seat::of("nobody"),
        ..drawn(world)
    };
    for known in [nobody, Match::default()] {
        let said = ask(&world.sheets, &world.typical, &known, &least());
        assert_eq!(said, [Some(Problem::NoSheet); 4]);
    }
}

#[test]
fn whoever_stops_waiting_is_told_so() {
    let Some(world) = world() else { return };
    let stopped = least();
    let same: Stop = stopped.stop.clone();
    same.pull();
    let said = ask(&world.sheets, &world.typical, &drawn(world), &stopped);
    assert_eq!(said, [Some(Problem::Stopped); 4]);
    assert!(!Effort::default().stop.pulled(), "a signal of its own");
}

/// Pulled in the middle, no answer made of fights that were not run gets out.
#[test]
fn a_question_stopped_halfway_has_no_answer() {
    let Some(world) = world() else { return };
    let long = effort();
    let stop = long.stop.clone();
    let known = drawn(world);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            stop.pull();
        });
        let said = try_advise(&world.sheets, &world.typical, &known, &long);
        assert_eq!(said.err(), Some(Problem::Stopped));
    });
}

#[test]
fn a_lane_without_a_champion_is_still_a_match() {
    let Some(world) = world() else { return };
    let mut known = drawn(world);
    known.enemies = vec![Seat {
        lane: Some(Lane::Top),
        ..Seat::default()
    }];
    known.allies.clear();
    let said = ask(&world.sheets, &world.typical, &known, &least());
    assert_eq!(said, [None; 4]);
}

/// The lane's cast stands in for whoever nobody knows. When it has no sheet, or there is no cast,
/// some fights have nobody to fight: no fault in the sheets of those who are there.
#[test]
fn a_fight_against_nobody_is_not_a_refused_one() {
    let Some(world) = world() else { return };
    let drawn = drawn(world);
    let gone = drawn.enemies[0].champion.clone().expect("somebody");
    let mut kits = kits().expect("read before");
    kits.retain(|id, _| !id.eq_ignore_ascii_case(&gone));
    let sheets = Sheets::new(&world.champions, kits, world.gear.clone());
    let only = Extra {
        champion: gone,
        share: 1.0,
    };
    let cast = LANES.map(|(_, lane)| (lane.to_string(), vec![only.clone()]));
    let known = Match {
        me: drawn.me,
        ..Match::default()
    };
    for cast in [BTreeMap::new(), BTreeMap::from(cast)] {
        let table = Typical {
            cast,
            ..Typical::default()
        };
        let answer = try_advise(&sheets, &table, &known, &least()).expect("an answer");
        assert_eq!(answer.refused, 0, "{:?}", table.cast.keys());
        let all = why_all(
            &sheets,
            &table,
            &known,
            &answer.order,
            &answer.order,
            &least(),
        );
        let mut seconds = all
            .expect("reasons")
            .into_iter()
            .filter_map(|why| why.second);
        assert!(seconds.all(|(_, behind)| behind.is_finite()));
    }
}
