//! Data that does not go out: one failing run per build, `approve`, and what it cannot release.

mod common;

use gamedata_publisher::engine::EngineFailure;
use gamedata_publisher::report::Outcome;
use gamedata_publisher::Error;
use serde_json::json;

use common::*;

fn suspicious(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.check();
    robot.edit(|world| world.price(1001, 3000));
    robot.later(1);
    robot
}

#[test]
fn a_suspicious_build_fails_one_run_and_then_stays_quiet() {
    let mut robot = suspicious("held-once");
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.outcome.exit_code(), report.release), (Outcome::Held, 3, Some(1)));
    assert!(report.approvable);
    let held = robot.index().held.unwrap();
    assert_eq!((held.patch.as_str(), robot.codes()), ("15.1.1", vec!["number-jump".to_string()]));
    assert!(held.reasons[0].detail.contains("Item 0 (1001) price 300 -> 3000"), "{}", held.reasons[0].detail);

    // Same sources: not even built.
    robot.later(1);
    let again = robot.check();
    assert_eq!((again, again.exit_code(), robot.icons_fetched()), (Outcome::StillHeld, 0, 0));
    assert_eq!(*robot.engine.calls.lock().unwrap(), 2);
    // Sources that changed and build the same database: built, and still no second failure.
    robot.edit(|world| world.revision += 1);
    assert_eq!(robot.check(), Outcome::StillHeld);
    assert_eq!(*robot.engine.calls.lock().unwrap(), 3);
    assert_eq!(robot.index().held.unwrap().since, held.since);
    // Another build with the same reason is the same problem, however its numbers moved.
    robot.edit(|world| world.price(1001, 4000));
    assert_eq!(robot.check(), Outcome::StillHeld);
    // Another reason is another failure; the holding did not start over.
    robot.edit(|world| world.price(1002, 4000));
    assert_eq!(robot.check(), Outcome::Held);
    assert_eq!(robot.index().held.unwrap().since, held.since);
}

#[test]
fn approve_publishes_the_held_build_without_the_network() {
    let robot = suspicious("approve");
    robot.check();
    *robot.network.offline.lock().unwrap() = true;
    robot.later(1);
    let report = robot.approve().unwrap();
    assert_eq!((report.outcome, report.release, report.outcome.exit_code()), (Outcome::Approved, Some(2), 0));
    assert_eq!(robot.index().held, None);
    assert!(robot.stored(2, "items.json").contains(r#""total":3000"#));
    assert!(!robot.folder.join("site/robot/v7/held.json").exists());
    assert!(matches!(robot.approve(), Err(Error::Refused(_))), "nothing left to approve");
    *robot.network.offline.lock().unwrap() = false;
    assert_eq!(robot.check(), Outcome::Unchanged);
}

#[test]
fn a_broken_build_is_not_released_by_approve() {
    let mut robot = Robot::new("broken");
    robot.check();
    robot.edit(|world| world.items.get_mut(&1001).unwrap()["into"] = json!(["9999"]));
    assert_eq!(robot.check(), Outcome::Held);
    assert_eq!(robot.codes(), ["broken-reference"]);
    let refused = robot.approve().err().unwrap().to_string();
    assert!(refused.contains("broken-reference") && refused.contains("9999"), "{refused}");
    assert_eq!((robot.index().release, robot.check()), (1, Outcome::StillHeld));
    // Fixed at the source: published, and nothing held any more.
    robot.edit(|world| world.items.get_mut(&1001).unwrap()["into"] = json!(["1002"]));
    assert_eq!(robot.check(), Outcome::Published);
    assert_eq!((robot.index().release, robot.index().held), (2, None));
}

#[test]
fn a_failing_engine_holds_the_first_publication_too() {
    let mut robot = Robot::new("engine");
    let failure = EngineFailure { champion: Some("C00".into()), reason: "empty build".into(), ..Default::default() };
    robot.engine.report.get_mut().unwrap().failures = vec![failure];
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, None, false));
    assert_eq!((report.reasons[0].code.as_str(), report.reasons[0].detail.as_str()), ("engine-failed", "C00: empty build"));
    assert!(robot.site().index().unwrap().is_none());
    assert_eq!(robot.check(), Outcome::StillHeld);
    // New checking code looks at the held build again.
    robot.engine.report.get_mut().unwrap().failures.clear();
    assert_eq!(robot.check(), Outcome::StillHeld);
    robot.ids.checker = "checks-2".into();
    assert_eq!(robot.check(), Outcome::Published);
}

#[test]
fn a_source_that_does_not_read_fails_once_and_is_tried_every_run() {
    let mut robot = Robot::new("unreadable");
    robot.check();
    let url = robot.world.files().keys().find(|url| url.ends_with("latest/en-US/champions.json")).unwrap().clone();
    robot.network.files.get_mut().unwrap().insert(url.clone(), "<html>".into());
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.approvable), (Outcome::Held, false));
    assert_eq!(robot.codes(), ["source-unreadable"]);
    assert_eq!(robot.check(), Outcome::StillHeld);
    robot.edit(|_| {});
    assert_eq!((robot.check(), robot.index().held, robot.index().release), (Outcome::Unchanged, None, 1));
}

#[test]
fn sources_that_go_back_clear_what_was_held() {
    let mut robot = suspicious("back");
    robot.check();
    robot.edit(|world| world.price(1001, 300));
    assert_eq!(robot.check(), Outcome::Unchanged);
    assert_eq!((robot.index().held, robot.state().held.is_none(), robot.index().release), (None, true, 1));
}
