//! The game's item files: absent or still being filled is a source that is down; another shape, or
//! too many formulas nobody reads, is a source that does not read.

mod common;

use gamedata_publisher::report::Outcome;
use serde_json::{json, Map, Value};

use common::*;

fn published(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.edit(World::add_optional_data);
    robot.check();
    robot.later(1);
    robot
}

// Rewrites the item records the network serves, until the next `edit`.
fn records(robot: &mut Robot, change: impl FnOnce(&mut Map<String, Value>)) {
    robot.export(|files| {
        let url = records_url("15.1");
        let mut all = serde_json::from_str(&files[&url]).unwrap();
        change(&mut all);
        files.insert(url, Value::Object(all).to_string());
    });
}

#[track_caller]
fn down(robot: &Robot) {
    let report = robot.try_check().unwrap();
    assert!(matches!(report.outcome, Outcome::SourcesDown { .. }), "{:?}", report.outcome);
    assert_eq!(robot.index().held, None);
}

#[test]
fn an_item_file_that_is_not_there_is_an_outage() {
    let mut robot = published("items-absent");
    robot.export(|files| {
        files.remove(&strings_url("15.1", "pt_br")).unwrap();
    });
    down(&robot);
    robot.edit(|_| {});
    robot.export(|files| {
        files.remove(&records_url("15.1")).unwrap();
    });
    robot.later(1);
    down(&robot);
}

#[test]
fn records_still_being_filled_are_an_outage_too() {
    let mut robot = published("items-incomplete");
    // One in twenty of forty items is two: a third one missing is a file still being filled.
    records(&mut robot, |all| {
        for id in 1001..1004 {
            all.remove(&format!("Items/{id}")).unwrap();
        }
    });
    down(&robot);
}

#[test]
fn item_files_that_do_not_read_hold_the_build() {
    let mut robot = published("items-shape");
    robot.garble("lol.stringtable.json", "<!DOCTYPE html><html></html>");
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.approvable), (Outcome::Held, false));
    assert_eq!(robot.codes(), ["source-unreadable"]);
}

#[test]
fn many_items_with_formulas_nobody_reads_hold_the_build() {
    let mut robot = published("items-formulas");
    records(&mut robot, |all| {
        for id in 1001..1004 {
            let record = all[&format!("Items/{id}")].as_object_mut().unwrap();
            record.remove("mDataValues");
            record.insert("mItemCalculations".into(), json!({ "Amp": { "__type": "NewCalculation" } }));
        }
    });
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.approvable), (Outcome::Held, false));
    assert!(report.reasons[0].detail.contains("3 of 40 items use unknown formulas"), "{:?}", report.reasons);
}
