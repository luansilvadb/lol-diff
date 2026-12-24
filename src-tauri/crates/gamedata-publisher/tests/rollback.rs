//! Going back publishes an older release under a new number, and nothing newer goes out by
//! itself afterwards.

mod common;

use gamedata_publisher::report::Outcome;
use gamedata_publisher::Error;

use common::*;

// Releases 1, 2 and 3, told apart by the price of an item.
fn three(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.check();
    for price in [311, 321] {
        robot.edit(|world| world.price(1001, price));
        robot.later(1);
        assert_eq!(robot.check(), Outcome::Published);
    }
    robot
}

fn price(robot: &Robot, release: u32) -> bool {
    let index = robot.index();
    assert_eq!(index.release, release);
    robot.stored(release, "items.json").contains(r#""total":321"#)
}

#[test]
fn a_rollback_is_a_new_release_with_the_older_files() {
    let robot = three("rollback");
    let report = robot.rollback(None).unwrap();
    assert_eq!((report.outcome, report.release), (Outcome::RolledBack, Some(4)));
    assert_eq!(robot.manifest(4).files, robot.manifest(2).files);
    assert!(!price(&robot, 4));
    assert_eq!(robot.codes(), ["rolled-back"]);
    // The sources still hold what was withdrawn: it is not published again, and no run fails.
    robot.later(1);
    assert_eq!((robot.check(), robot.check().exit_code()), (Outcome::StillHeld, 0));
    assert_eq!(robot.index().release, 4);
}

#[test]
fn newer_data_after_a_rollback_waits_for_approve() {
    let mut robot = three("rollback-newer");
    robot.rollback(None).unwrap();
    robot.edit(|world| world.revision += 1);
    assert_eq!(robot.check(), Outcome::StillHeld, "the withdrawn data built again");
    robot.edit(|world| world.price(1002, 330));
    assert_eq!((robot.check(), robot.check()), (Outcome::Held, Outcome::StillHeld));
    assert_eq!((robot.index().release, robot.codes()), (4, vec!["rolled-back".to_string()]));
    robot.approve().unwrap();
    assert_eq!((robot.index().release, robot.index().held, robot.state().pinned), (5, None, false));
    robot.edit(|world| world.price(1003, 340));
    assert_eq!(robot.check(), Outcome::Published, "back to normal");
}

#[test]
fn approve_right_after_a_rollback_undoes_it() {
    let robot = three("rollback-undo");
    robot.rollback(None).unwrap();
    robot.approve().unwrap();
    assert!(price(&robot, 5));
}

#[test]
fn rolling_back_again_goes_further_and_a_number_chooses() {
    let robot = three("rollback-twice");
    robot.rollback(None).unwrap();
    robot.rollback(None).unwrap();
    assert_eq!(robot.manifest(5).files, robot.manifest(1).files);
    assert!(matches!(robot.rollback(None), Err(Error::Refused(_))), "nothing older");
    assert!(matches!(robot.rollback(Some(1)), Err(Error::Refused(_))), "the same content");
    assert!(matches!(robot.rollback(Some(99)), Err(Error::Refused(_))), "no such release");
    assert_eq!(robot.rollback(Some(3)).unwrap().release, Some(6));
    assert!(price(&robot, 6));
}

#[test]
fn there_is_nothing_to_go_back_to_from_the_first_release() {
    let robot = Robot::new("rollback-first");
    assert!(matches!(robot.rollback(None), Err(Error::Refused(_))));
    robot.check();
    assert!(matches!(robot.rollback(None), Err(Error::Refused(_))));
    assert_eq!(robot.index().release, 1);
}
