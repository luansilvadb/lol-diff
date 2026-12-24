//! Reasons by the hundred, and data newer than what the owner withdrew.

mod common;

use gamedata_publisher::limits::MAX_SUBJECTS;
use gamedata_publisher::problems::Problems;
use gamedata_publisher::report::Outcome;
use serde_json::json;

use common::*;

// Every price and two numbers of every champion: more subjects than are told apart.
fn break_all(world: &mut World, price: u32) {
    for id in 1001..1041 {
        world.price(id, price);
    }
    for champion in world.champions.values_mut() {
        champion["stats"] = json!({ "hp": price, "attackrange": price });
    }
}

#[test]
fn reasons_by_the_hundred_warn_once_and_do_not_grow_the_state() {
    let mut robot = Robot::new("bulk-many");
    robot.check();
    robot.edit(|world| break_all(world, 3000));
    assert_eq!(robot.check(), Outcome::Held);
    for n in 0..10u32 {
        robot.later(1);
        robot.edit(|world| {
            break_all(world, 3000 + n);
            // Some are sound again, others not: still the same flood.
            for id in 1001..1001 + 4 * n {
                world.price(id, 300 + 10 * (id - 1001));
            }
        });
        assert_eq!(robot.check(), Outcome::StillHeld, "hour {n}");
    }
    // All that is remembered of the flood.
    let state = robot.state();
    let announced = state.held.unwrap().episode.announced;
    assert_eq!(announced.iter().collect::<Vec<_>>(), [("number-jump", "*")]);
    assert_eq!(state.warned_at.len(), 1, "{:?}", state.warned_at);
}

#[test]
fn subjects_that_pile_up_over_the_runs_count_as_one_too() {
    let mut told = Problems::default();
    for n in 0..1000 {
        let mut run = Problems::default();
        run.add("number-jump", &format!("item {n} price"));
        told.merge(&run);
        assert!(told.iter().count() <= MAX_SUBJECTS);
    }
    assert!(told.covers("number-jump", "item 5000 price"));
    assert!(!told.covers("items-removed", "item 1"));
}

#[test]
fn newer_data_after_a_rollback_warns_once_and_the_withdrawn_data_never() {
    let mut robot = Robot::new("bulk-rollback");
    robot.check();
    for price in [500, 900] {
        robot.edit(|world| world.price(1001, price));
        assert_eq!(robot.check(), Outcome::Published);
    }
    robot.rollback(Some(1)).unwrap();
    let mut hour = |change: &dyn Fn(&mut World)| {
        robot.later(1);
        robot.edit(change);
        robot.check()
    };
    // The withdrawn data, built again: its jump from the restored release is no news.
    assert_eq!(hour(&|world| world.revision += 1), Outcome::StillHeld);
    assert_eq!(hour(&|world| world.price(1002, 320)), Outcome::Held);
    assert_eq!(hour(&|world| world.price(1002, 330)), Outcome::StillHeld);
    assert_eq!(hour(&|world| world.price(1002, 310)), Outcome::StillHeld);
    for n in 0..30 {
        assert_eq!(hour(&|world| world.revision += 1), Outcome::StillHeld, "hour {n}");
    }
}
