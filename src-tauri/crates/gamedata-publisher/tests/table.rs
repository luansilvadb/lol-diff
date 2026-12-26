//! The table of usual builds: made when what it is worked out from changes, taken from the site
//! otherwise.

mod common;

use gamedata_publisher::engine::EngineFailure;
use gamedata_publisher::report::Outcome;
use serde_json::json;

use common::*;

fn made(robot: &Robot) -> usize {
    *robot.table.calls.lock().unwrap()
}

fn paired(robot: &Robot) -> usize {
    *robot.table.pairs.lock().unwrap()
}

#[test]
fn a_build_from_the_same_sheets_takes_the_table_the_site_has() {
    let mut robot = Robot::new("table-kept");
    robot.check();
    assert_eq!(made(&robot), 1);
    // Sources that changed and build the same sheets.
    robot.edit(|world| world.revision += 1);
    robot.later(1);
    robot.check();
    assert_eq!((*robot.engine.calls.lock().unwrap(), made(&robot)), (1, 1));
    // The builder is new and nothing it wrote changed.
    robot.ids.builder = "builder-2".into();
    robot.later(1);
    robot.check();
    assert_eq!(made(&robot), 1);
}

#[test]
fn other_sheets_or_another_planner_ask_for_another_table() {
    let mut robot = Robot::new("table-new");
    robot.check();
    robot.edit(|world| world.version = "15.2.1".into());
    robot.later(1);
    assert_eq!((robot.check(), made(&robot)), (Outcome::Published, 2));
    robot.ids.table = "coach-2".into();
    robot.ids.builder = "builder-2".into();
    robot.later(1);
    robot.check();
    assert_eq!(made(&robot), 3);
}

#[test]
fn a_table_the_site_did_not_keep_is_made_again() {
    let mut robot = Robot::new("table-lost");
    robot.check();
    // Nothing is stored of a build that nobody may get, its table included.
    robot.engine.report.lock().unwrap().failures.push(EngineFailure { reason: "broken".into(), ..Default::default() });
    robot.edit(|world| world.version = "15.2.1".into());
    robot.later(1);
    assert_eq!((robot.check(), made(&robot)), (Outcome::Held, 2));
    robot.engine.report.lock().unwrap().failures.clear();
    robot.ids.checker = "checks-2".into();
    robot.later(1);
    assert_eq!((robot.check(), made(&robot)), (Outcome::Published, 3));
}

#[test]
fn a_table_that_cannot_be_made_holds_the_data_and_nothing_goes_out() {
    let mut robot = Robot::new("table-broken");
    robot.check();
    *robot.table.broken.lock().unwrap() = Some("the usual builds could not be worked out".into());
    robot.edit(|world| world.version = "15.2.1".into());
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.approvable, robot.index().release), (Outcome::Held, false, 1));
    assert!(report.reasons[0].detail.contains("usual builds"), "{:?}", report.reasons);
}

#[test]
fn rates_that_move_keep_the_table_until_somebody_is_played_in_another_lane() {
    let mut robot = Robot::new("table-rates");
    *robot.table.only.lock().unwrap() = Some("TOP");
    let played = |world: &mut World, middle: f64| {
        world.add_optional_data();
        world.game.rates["TOP"]["100"] = json!(0.02 + middle);
        world.game.rates["MIDDLE"] = json!({ "100": middle });
        world.revision += 1;
    };
    robot.edit(|world| played(world, 0.0));
    assert_eq!((robot.check(), made(&robot)), (Outcome::Published, 1));
    robot.edit(|world| played(world, 0.001));
    robot.later(1);
    assert_eq!((robot.check(), made(&robot)), (Outcome::Published, 1));
    // Played in the middle by now, where the table has nothing for it.
    robot.edit(|world| played(world, 0.05));
    robot.later(1);
    robot.check();
    assert_eq!(made(&robot), 2);
}

#[test]
fn the_pairs_are_made_again_only_with_the_usual_builds() {
    let mut robot = Robot::new("pairs-kept");
    robot.check();
    robot.edit(|world| world.revision += 1);
    robot.ids.builder = "builder-2".into();
    robot.later(1);
    robot.check();
    assert_eq!((made(&robot), paired(&robot)), (1, 1));
    robot.edit(|world| world.version = "15.2.1".into());
    robot.later(1);
    assert_eq!((robot.check(), paired(&robot)), (Outcome::Published, 2));
}
