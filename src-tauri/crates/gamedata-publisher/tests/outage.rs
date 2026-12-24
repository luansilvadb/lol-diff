//! Sources and icons that cannot be fetched: no failure for a day, then one.

mod common;

use gamedata_publisher::report::Outcome;

use common::*;

#[test]
fn an_unreachable_source_fails_once_after_a_day() {
    let robot = Robot::new("outage");
    robot.check();
    *robot.network.offline.lock().unwrap() = true;
    robot.later(1);
    let first = robot.check();
    assert!(matches!(first, Outcome::SourcesDown { .. }) && first.exit_code() == 0, "{first:?}");
    let since = robot.state().outage.unwrap().since;
    robot.later(23);
    assert_eq!(robot.check(), Outcome::SourcesDown { since });
    robot.later(1);
    let due = robot.check();
    assert_eq!((due, due.exit_code()), (Outcome::SourcesDownTooLong { since }, 4));
    robot.later(1);
    assert_eq!(robot.check(), Outcome::SourcesDown { since });
    // The robot is alive all along, and says so.
    assert!(robot.index().checked_at > robot.index().published_at);
    *robot.network.offline.lock().unwrap() = false;
    assert_eq!(robot.check(), Outcome::Unchanged);
    assert_eq!(robot.state().outage, None);
}

#[test]
fn a_source_down_before_the_first_publication_is_recorded_too() {
    let robot = Robot::new("outage-first");
    *robot.network.offline.lock().unwrap() = true;
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    robot.later(24);
    assert!(matches!(robot.check(), Outcome::SourcesDownTooLong { .. }));
    assert!(robot.site().index().unwrap().is_none());
}

#[test]
fn a_missing_icon_publishes_nothing_and_the_others_are_not_fetched_again() {
    let robot = Robot::new("icons");
    *robot.network.broken.lock().unwrap() = Some("/item/1001.png".into());
    let report = robot.try_check().unwrap();
    assert!(matches!(report.outcome, Outcome::SourcesDown { .. }), "{:?}", report.outcome);
    assert!(report.warnings[0].starts_with("1 icons could not be downloaded"), "{:?}", report.warnings);
    assert_eq!((report.release, robot.icons_fetched()), (None, 110));
    robot.later(24);
    assert_eq!(robot.check().exit_code(), 4);
    assert_eq!(robot.icons_fetched(), 1, "only the missing one");
    *robot.network.broken.lock().unwrap() = None;
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release), (Outcome::Published, Some(1)));
    assert_eq!(report.icons.unwrap().downloaded, 1);
}

#[test]
fn a_patch_whose_data_is_not_up_yet_waits() {
    let mut robot = Robot::new("patch-late");
    robot.check();
    robot.edit(|world| world.version = "15.2.1".into());
    *robot.network.broken.lock().unwrap() = Some("/cdn/15.2.1/data/".into());
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!((robot.index().release, robot.index().patch.as_str()), (1, "15.1.1"));
}

#[test]
fn an_outage_after_a_recovery_fails_again_a_day_later() {
    let robot = Robot::new("outage-again");
    robot.check();
    *robot.network.offline.lock().unwrap() = true;
    robot.check();
    robot.later(24);
    assert_eq!(robot.check().exit_code(), 4);
    *robot.network.offline.lock().unwrap() = false;
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Unchanged);
    *robot.network.offline.lock().unwrap() = true;
    robot.later(1);
    let since = match robot.check() {
        Outcome::SourcesDown { since } => since,
        other => panic!("{other:?}"),
    };
    assert_eq!(robot.state().outage.unwrap().since, since);
    robot.later(23);
    assert_eq!(robot.check(), Outcome::SourcesDown { since });
    robot.later(1);
    assert_eq!(robot.check(), Outcome::SourcesDownTooLong { since });
}
