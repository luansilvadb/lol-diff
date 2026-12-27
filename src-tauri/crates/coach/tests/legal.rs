//! What to bring and what to rank up, for every champion there is: always something the game
//! accepts, checked here by the game's rules and not by the code that chooses.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};

use coach::{advise_perks_with, advise_skills_with, settle_perks, Effort, Lane, Match, Seat};
use common::rules::{check_order, check_page, SHARDS};
use common::{effort, midgame, team, world, Draw, World, LANES};
use gamedata::Champion;

/// As little work as there can be: whether something is legal does not depend on how good it is.
fn least() -> Effort {
    let mut least = effort();
    least.lineups = 1;
    least.planner.threads = 1;
    least.planner.budget = 1;
    least
}

/// Without optimisation each champion takes seconds, and one in this many has to do. In release,
/// and in the table of usual builds (`table.rs`), it is every one of them.
const EVERY: usize = if cfg!(debug_assertions) { 6 } else { 1 };

/// Every champion in the lane it is played in most.
fn everyone(world: &World) -> Vec<(&Champion, Lane)> {
    let rate = |c: &Champion, lane: &str| {
        let rates = c.position_rates.as_ref();
        rates.and_then(|r| r.get(lane).copied()).unwrap_or(0.0)
    };
    let lane = |c: &Champion| {
        let most = |a: &&(Lane, &str), b: &&(Lane, &str)| rate(c, a.1).total_cmp(&rate(c, b.1));
        LANES.iter().max_by(most).expect("five lanes").0
    };
    let some = world.champions.iter().step_by(EVERY);
    some.map(|c| (c, lane(c))).collect()
}

/// Runs `check` over all of `list`, a few at a time.
fn each<T: Sync>(list: &[T], check: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..effort().planner.threads {
            scope.spawn(|| {
                while let Some(one) = list.get(next.fetch_add(1, Ordering::Relaxed)) {
                    check(one);
                }
            });
        }
    });
}

fn alone(champion: &Champion, lane: Lane) -> Match {
    Match {
        me: Seat::at(&champion.id, lane),
        ..Match::default()
    }
}

#[test]
fn every_champion_gets_a_page_the_game_accepts() {
    let Some(world) = world() else { return };
    each(&everyone(world), |&(champion, lane)| {
        let known = alone(champion, lane);
        let all = settle_perks(&world.sheets, &world.typical, &known, &least(), 1);
        let all = all.unwrap_or_else(|| panic!("{}: no answer", champion.id));
        for advice in &all {
            check_page(world, &champion.id, lane, &advice.page, true);
            if let Some((page, behind)) = &advice.second {
                check_page(world, &champion.id, lane, page, true);
                assert_ne!(page.runes[0], advice.page.runes[0], "{}", champion.id);
                assert!(*behind >= -1e-9, "{}: {behind}", champion.id);
            }
        }
    });
}

#[test]
fn every_champion_gets_an_order_of_skills_the_game_accepts() {
    let Some(world) = world() else { return };
    each(&everyone(world), |&(champion, lane)| {
        let known = alone(champion, lane);
        let told = advise_skills_with(&world.sheets, &world.typical, &known, &least());
        let advice = told.unwrap_or_else(|| panic!("{}: no answer", champion.id));
        check_order(champion, &advice.order);
        if let Some((order, _)) = &advice.second {
            check_order(champion, order);
        }
        assert_eq!(advice.now, 1, "{}", champion.id);
    });
}

/// Whoever went another way is told where the next points go, and nothing about the past.
#[test]
fn an_order_goes_on_from_whatever_was_ranked_up() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(5);
    let me = team(world, &mut draw, |c| {
        c.spells.iter().all(|s| s.maxrank <= 5)
    })
    .swap_remove(2);
    let mut known = Match {
        minute: 9.0,
        me,
        ..Match::default()
    };
    known.me.level = Some(8);
    known.me.ranks = Some([1, 1, 4, 1]);
    let advice = advise_skills_with(&world.sheets, &world.typical, &known, &least());
    let advice = advice.expect("a sheet");
    assert_eq!((advice.now, advice.order.len()), (1, 11), "{advice:?}");
    assert_eq!(advice.order.matches('E').count(), 1, "{advice:?}");
}

#[test]
fn the_same_question_gets_the_same_answer() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(11);
    let (mine, theirs) = (
        team(world, &mut draw, |_| true),
        team(world, &mut draw, |_| true),
    );
    let mut known = midgame(mine[3].clone(), mine[..3].to_vec(), theirs);
    known.minute = 0.0;
    let ask = |threads: usize| {
        let mut effort = least();
        effort.planner.threads = threads;
        let (sheets, table) = (&world.sheets, &world.typical);
        (
            advise_perks_with(sheets, table, &known, &effort),
            advise_skills_with(sheets, table, &known, &effort),
        )
    };
    let once = ask(1);
    assert!(once.0.is_some() && once.1.is_some());
    assert_eq!(once, ask(effort().planner.threads));
}

/// The rows of shards are not in the sheets: at least every one of them has to be.
#[test]
fn every_shard_of_the_rows_has_a_sheet() {
    let Some(world) = world() else { return };
    for id in SHARDS.concat() {
        assert!(
            world.gear.shards.iter().any(|shard| shard.id == id),
            "no shard {id}"
        );
    }
}
