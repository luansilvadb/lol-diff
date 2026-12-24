//! One episode of held data: a run fails for a reason nobody was told about, and for nothing
//! else, however the sources move meanwhile.

mod common;

use gamedata_publisher::engine::EngineFailure;
use gamedata_publisher::report::{text, Outcome};
use serde_json::json;

use common::*;

// The price jump of item 1001, held and announced.
fn held(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.check();
    assert_eq!(hour(&mut robot, |world| world.price(1001, 3000)), Outcome::Held);
    robot
}

// The run an hour later, after the sources changed like this.
fn hour(robot: &mut Robot, change: impl FnOnce(&mut World)) -> Outcome {
    robot.later(1);
    robot.edit(change);
    robot.check()
}

#[test]
fn harmless_changes_do_not_warn_again_and_the_newest_build_is_the_one_approved() {
    let mut robot = held("episode-harmless");
    let since = robot.index().held.unwrap().since;
    for n in 1..=48 {
        assert_eq!(hour(&mut robot, |world| world.price(1002, 310 + n)), Outcome::StillHeld, "hour {n}");
    }
    assert_eq!(robot.index().held.unwrap().since, since);
    let report = robot.try_check().unwrap();
    assert!(text(&report).contains("latest build judged"), "{}", text(&report));
    robot.approve().unwrap();
    assert!(robot.stored(2, "items.json").contains(r#""total":358"#));
}

#[test]
fn the_numbers_of_a_known_reason_may_move() {
    let mut robot = Robot::new("episode-numbers");
    robot.check();
    robot.engine.report.get_mut().unwrap().same_percent = Some(74.0);
    assert_eq!(hour(&mut robot, |world| world.price(1001, 3000)), Outcome::Held);
    assert_eq!(robot.codes(), ["number-jump", "builds-changed"]);
    robot.engine.report.get_mut().unwrap().same_percent = Some(73.0);
    assert_eq!(hour(&mut robot, |world| world.price(1001, 3100)), Outcome::StillHeld);
    let held = robot.index().held.unwrap();
    assert!(held.reasons[0].detail.ends_with("300 -> 3100"), "{}", held.reasons[0].detail);
    assert_eq!(held.reasons[1].detail, "27.0% of the main builds changed");
}

#[test]
fn a_new_reason_warns_once_and_one_that_leaves_or_returns_does_not() {
    let mut robot = held("episode-new");
    assert_eq!(hour(&mut robot, |world| world.price(1002, 320)), Outcome::StillHeld);
    assert_eq!(hour(&mut robot, |world| world.price(1003, 3000)), Outcome::Held);
    assert_eq!(hour(&mut robot, |world| world.price(1001, 300)), Outcome::StillHeld);
    assert_eq!(hour(&mut robot, |world| world.price(1001, 3000)), Outcome::StillHeld);
    // Another number of an item already held is another reason.
    let faster = json!("<stats>90 Move Speed</stats>");
    assert_eq!(hour(&mut robot, |world| world.items.get_mut(&1003).unwrap()["description"] = faster), Outcome::Held);
}

#[test]
fn an_episode_that_returns_within_a_day_waits_and_a_later_one_does_not() {
    let mut robot = held("episode-again");
    assert_eq!(hour(&mut robot, |world| world.price(1001, 300)), Outcome::Unchanged);
    assert_eq!(hour(&mut robot, |world| world.price(1001, 3500)), Outcome::StillHeld);
    for n in 3..24 {
        assert_eq!(hour(&mut robot, |world| world.price(1002, 310 + n)), Outcome::StillHeld, "hour {n}");
    }
    assert_eq!(hour(&mut robot, |world| world.price(1002, 340)), Outcome::Held);
    assert_eq!(hour(&mut robot, |world| world.price(1002, 341)), Outcome::StillHeld);
    let back = |world: &mut World| {
        world.price(1001, 300);
        world.price(1002, 310);
    };
    assert_eq!(hour(&mut robot, back), Outcome::Unchanged);
    robot.later(48);
    assert_eq!(hour(&mut robot, |world| world.price(1001, 3000)), Outcome::Held);
}

#[test]
fn a_new_reason_during_the_wait_tells_all_of_them_at_once() {
    let mut robot = held("episode-wait");
    assert_eq!(hour(&mut robot, |world| world.price(1001, 300)), Outcome::Unchanged);
    assert_eq!(hour(&mut robot, |world| world.price(1001, 3000)), Outcome::StillHeld);
    assert_eq!(hour(&mut robot, |world| world.price(1003, 3000)), Outcome::Held);
    for n in 0..30 {
        assert_eq!(hour(&mut robot, |world| world.revision += 1), Outcome::StillHeld, "hour {n}");
    }
}

#[test]
fn an_engine_failure_is_told_apart_by_champion_and_role() {
    let mut robot = Robot::new("episode-engine");
    robot.check();
    let mut failing = |champion: &str, enemy: &str, item: u32, price: u32| {
        let failure = EngineFailure {
            champion: Some(champion.into()),
            role: Some("MIDDLE".into()),
            enemy: Some(enemy.into()),
            reason: format!("item {item} is not in the database"),
        };
        robot.engine.report.get_mut().unwrap().failures = vec![failure];
        hour(&mut robot, |world| world.price(1002, price))
    };
    assert_eq!(failing("C00", "Darius", 3001, 320), Outcome::Held);
    assert_eq!(failing("C00", "Ahri", 3002, 330), Outcome::StillHeld);
    assert_eq!(failing("C01", "Ahri", 3002, 340), Outcome::Held);
}
