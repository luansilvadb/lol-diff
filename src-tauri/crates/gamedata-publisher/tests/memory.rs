//! A memory of the robot that does not read: what can be made again is, with a warning; the lock of
//! a rollback is never guessed.

mod common;

use std::path::PathBuf;

use gamedata_publisher::report::{Outcome, Report};
use serde_json::{json, Value};

use common::*;

fn memory(robot: &Robot, name: &str) -> PathBuf {
    robot.folder.join("site/robot/v8").join(name)
}

fn read(robot: &Robot, name: &str) -> String {
    std::fs::read_to_string(memory(robot, name)).unwrap()
}

fn warned(report: &Report, name: &str) -> bool {
    report.warnings.iter().any(|warning| warning.contains(name))
}

/// Makes the stored hold one of an older format: `missing field 'problems'`.
fn age(robot: &Robot) {
    let mut state: Value = serde_json::from_str(&read(robot, "state.json")).unwrap();
    state["held"].as_object_mut().unwrap().remove("problems").expect("a hold");
    std::fs::write(memory(robot, "state.json"), state.to_string()).unwrap();
}

fn held(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.check();
    robot.edit(|world| world.price(1001, 3000));
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Held);
    robot
}

#[test]
fn lost_icon_memory_only_costs_the_downloads() {
    let mut robot = Robot::new("memory-icons");
    robot.check();
    std::fs::write(memory(&robot, "icons.json"), r#"{"an":1}"#).unwrap();
    robot.edit(|world| world.price(1001, 310));
    let report = robot.try_check().unwrap();
    assert_eq!(report.outcome, Outcome::Published);
    assert!(warned(&report, "icons.json") && robot.icons_fetched() > 0, "{:?}", report.warnings);
    // A build the patch had no part in: the memory is read again.
    robot.edit(|world| world.fork = serde_json::json!({ "Nobody": null }));
    assert!(!warned(&robot.try_check().unwrap(), "icons.json"));
    assert_eq!(robot.icons_fetched(), 0);
}

#[test]
fn a_state_of_another_format_is_judged_again_and_publishes_nothing_refused() {
    let robot = held("memory-state");
    age(&robot);
    let report = robot.try_check().unwrap();
    assert!(warned(&report, "state.json"), "{:?}", report.warnings);
    assert_eq!((robot.index().release, robot.codes()), (1, vec!["number-jump".to_string()]));
    robot.approve().unwrap();
    assert_eq!(robot.index().release, 2);
}

#[test]
fn the_lock_of_a_rollback_outlives_a_state_of_another_format() {
    let mut robot = Robot::new("memory-pinned");
    robot.check();
    robot.edit(|world| world.price(1001, 310));
    robot.check();
    robot.rollback(None).unwrap();
    let rolled_back = robot.state().rolled_back;
    age(&robot);
    assert!(warned(&robot.try_check().unwrap(), "state.json"));
    assert_eq!((robot.state().pinned, robot.state().rolled_back, robot.index().release), (true, rolled_back, 3));
    robot.edit(|world| world.price(1002, 330));
    robot.check();
    assert_eq!((robot.index().release, robot.codes()), (3, vec!["rolled-back".to_string()]));
}

#[test]
fn a_state_that_cannot_tell_of_a_lock_stops_every_command() {
    let mut robot = Robot::new("memory-unknown");
    robot.check();
    robot.edit(|world| world.price(1001, 310));
    robot.check();
    robot.rollback(None).unwrap();
    let index = robot.index();
    for broken in ["{\"pinned\": tr", "<<<<<<< HEAD", r#"{"held":null}"#, r#"{"pinned":"yes","rolledBack":[]}"#] {
        std::fs::write(memory(&robot, "state.json"), broken).unwrap();
        for result in [robot.try_check(), robot.approve(), robot.rollback(Some(1))] {
            let error = result.expect_err(broken).to_string();
            assert!(error.contains("state.json") && error.contains(r#"{"pinned":true,"rolledBack":[]}"#), "{error}");
        }
        assert_eq!((read(&robot, "state.json"), robot.index()), (broken.to_string(), index.clone()));
    }
    // What the message asks of the owner.
    std::fs::write(memory(&robot, "state.json"), r#"{"pinned":true,"rolledBack":[]}"#).unwrap();
    robot.edit(|world| world.price(1002, 330));
    robot.check();
    assert_eq!((robot.index().release, robot.codes()), (3, vec!["rolled-back".to_string()]));
}

#[test]
fn a_held_build_that_does_not_read_or_is_gone_is_built_again() {
    let robot = held("memory-held");
    for damage in [Some(json!({ "patch": 15 }).to_string()), None] {
        match &damage {
            Some(text) => std::fs::write(memory(&robot, "held.json"), text).unwrap(),
            None => std::fs::remove_file(memory(&robot, "held.json")).unwrap(),
        }
        let refused = robot.approve().err().unwrap().to_string();
        assert!(refused.contains("check"), "{refused}");
        // Same sources: built all the same.
        let report = robot.try_check().unwrap();
        assert_eq!((report.outcome, warned(&report, "held.json")), (Outcome::StillHeld, damage.is_some()));
    }
    robot.approve().unwrap();
    assert!(robot.stored(2, "items.json").contains(r#""total":3000"#));
}

#[test]
fn what_an_earlier_robot_remembered_of_a_table_there_no_longer_is_changes_nothing() {
    let mut robot = Robot::new("memory-pairs");
    robot.check();
    let mut state: Value = serde_json::from_str(&read(&robot, "state.json")).unwrap();
    state["draft"] = state["table"].clone();
    std::fs::write(memory(&robot, "state.json"), state.to_string()).unwrap();
    robot.edit(|world| world.price(1001, 310));
    let report = robot.try_check().unwrap();
    assert!(!warned(&report, "state.json") && report.outcome == Outcome::Published, "{:?}", report.warnings);
    assert!(!read(&robot, "state.json").contains("\"draft\""));
}
