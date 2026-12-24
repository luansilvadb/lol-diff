//! Which runs fail for held data as time passes: every new problem once, the same problem at most
//! once a day, and none that lasts stays unannounced.

mod common;

use gamedata_publisher::report::Outcome;

use common::*;

fn published(name: &str) -> Robot {
    let robot = Robot::new(name);
    assert_eq!(robot.check(), Outcome::Published);
    robot
}

fn repair(robot: &mut Robot) {
    robot.edit(|_| {});
}

#[test]
fn a_problem_that_lasts_fails_one_run_however_long_it_lasts() {
    let mut robot = published("warn-lasting");
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    for _ in 0..3 {
        robot.later(30);
        assert_eq!(robot.check(), Outcome::StillHeld);
    }
}

#[test]
fn a_breakage_that_comes_back_fails_again() {
    let mut robot = published("warn-again");
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    repair(&mut robot);
    assert_eq!(robot.check(), Outcome::Unchanged);
    robot.later(48);
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
}

#[test]
fn one_that_comes_back_within_a_day_fails_when_the_day_is_over() {
    let mut robot = published("warn-soon");
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    robot.later(1);
    repair(&mut robot);
    assert_eq!(robot.check(), Outcome::Unchanged);
    robot.later(1);
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::StillHeld);
    robot.later(21);
    assert_eq!(robot.check(), Outcome::StillHeld);
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Held);
    robot.later(100);
    assert_eq!(robot.check(), Outcome::StillHeld);
}

#[test]
fn the_wait_ends_also_when_the_sources_have_not_changed_since() {
    let mut robot = published("warn-unbuilt");
    robot.edit(|world| world.price(1001, 3000));
    assert_eq!(robot.check(), Outcome::Held);
    robot.edit(|world| world.price(1001, 300));
    assert_eq!(robot.check(), Outcome::Unchanged);
    robot.later(1);
    robot.edit(|world| world.price(1001, 3000));
    assert_eq!(robot.check(), Outcome::StillHeld);
    let built = *robot.engine.calls.lock().unwrap();
    robot.later(22);
    assert_eq!(robot.check(), Outcome::StillHeld);
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.outcome.exit_code(), report.approvable), (Outcome::Held, 3, true));
    assert_eq!(report.reasons[0].code, "number-jump");
    assert_eq!(*robot.engine.calls.lock().unwrap(), built, "nothing was built for it");
    robot.later(1);
    assert_eq!(robot.check(), Outcome::StillHeld);
}

#[test]
fn a_source_that_goes_back_and_forth_fails_once_a_day() {
    let mut robot = published("warn-flapping");
    let mut failed = Vec::new();
    for hour in 0..48 {
        if hour % 2 == 0 {
            robot.garble("champions.json", "<html>");
        } else {
            repair(&mut robot);
        }
        if robot.check().exit_code() != 0 {
            failed.push(hour);
        }
        robot.later(1);
    }
    assert_eq!(failed, [0, 24]);
}

#[test]
fn a_source_that_stays_broken_is_one_problem_however_its_error_reads() {
    let mut robot = published("warn-same-source");
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    robot.garble("champions.json", "[1,");
    robot.later(1);
    assert_eq!(robot.check(), Outcome::StillHeld);
    repair(&mut robot);
    robot.garble("items.cdtb.bin.json", "<html>");
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Held, "another source is another problem");
}

#[test]
fn a_waiting_failure_does_not_need_the_sources_to_be_up() {
    let mut robot = published("warn-offline");
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    repair(&mut robot);
    robot.check();
    robot.later(1);
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::StillHeld);
    *robot.network.offline.lock().unwrap() = true;
    robot.later(23);
    assert_eq!(robot.check(), Outcome::Held);
    assert_eq!(robot.codes(), ["source-unreadable"]);
}

#[test]
fn a_run_that_fails_for_an_outage_keeps_the_waiting_failure_for_the_next() {
    let mut robot = published("warn-both");
    robot.garble("champions.json", "<html>");
    robot.check();
    repair(&mut robot);
    robot.check();
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::StillHeld);
    *robot.network.offline.lock().unwrap() = true;
    robot.later(1);
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    robot.later(24);
    assert!(matches!(robot.check(), Outcome::SourcesDownTooLong { .. }));
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Held);
}
