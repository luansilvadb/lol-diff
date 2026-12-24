//! Optional data that goes missing: a source that arrives and says less than it did. Nothing
//! else looks wrong, so it must not go out by itself.

mod common;

use gamedata_builder::source::FORK;
use gamedata_publisher::report::Outcome;
use serde_json::{json, Value};

use common::*;

const STATISTICS: &str = "rcp-fe-lol-champion-statistics.js";
const STRINGS: &str = "lol.stringtable.json";
const RECORDS: &str = "items.cdtb.bin.json";

fn published(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.edit(World::add_optional_data);
    assert_eq!(robot.check(), Outcome::Published);
    robot.later(1);
    robot
}

fn empty(world: &mut World, file: &str) {
    match file {
        "champions.json" => world.fork = json!({}),
        STATISTICS => world.game.rates = no_rates(),
        _ => world.game.effects = false,
    }
}

fn nulled(entries: &mut Value) {
    entries.as_object_mut().unwrap().values_mut().for_each(|e| *e = Value::Null);
}

// The world builds the records itself: they are nulled in what the network serves.
fn null(robot: &mut Robot, file: &str) {
    match file {
        "champions.json" => robot.edit(|world| nulled(&mut world.fork)),
        STATISTICS => robot.edit(|world| world.game.rates.as_object_mut().unwrap().values_mut().for_each(nulled)),
        _ => {
            let mut records: Value = serde_json::from_str(&robot.network.files.get_mut().unwrap()[&records_url("15.1")]).unwrap();
            nulled(&mut records);
            robot.garble(file, &records.to_string());
        }
    }
}

/// The address of a source file and what its error says about null entries.
fn source(file: &str) -> (String, &'static str) {
    match file {
        "champions.json" => (format!("{FORK}/{file}"), "such as"),
        STATISTICS => (statistics_url("15.1"), "TOP: invalid type: null"),
        _ => (records_url("15.1"), "such as"),
    }
}

#[test]
fn a_source_file_that_arrives_empty_holds_the_build_until_approved() {
    for (index, file) in ["champions.json", STATISTICS, STRINGS].into_iter().enumerate() {
        let mut robot = published(&format!("coverage-empty-{index}"));
        robot.edit(|world| empty(world, file));
        let report = robot.try_check().unwrap();
        assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, Some(1), true), "{file}");
        assert_eq!(robot.codes(), ["coverage-lost"], "{file}: {:?}", report.reasons);
        assert_eq!(robot.approve().unwrap().release, Some(2), "{file}");
    }
}

#[test]
fn a_source_file_of_null_entries_does_not_read() {
    for (index, file) in ["champions.json", STATISTICS, RECORDS].into_iter().enumerate() {
        let mut robot = published(&format!("coverage-null-{index}"));
        null(&mut robot, file);
        let report = robot.try_check().unwrap();
        assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, Some(1), false), "{file}");
        assert_eq!(robot.codes(), ["source-unreadable"], "{file}");
        let detail = &report.reasons[0].detail;
        let (url, says) = source(file);
        assert!(detail.contains(&url) && detail.contains(says), "{detail}");
    }
}

#[test]
fn champions_and_items_the_sources_do_not_list_yet_are_no_loss() {
    let mut robot = published("coverage-new");
    robot.edit(|world| {
        world.version = "15.2.1".into();
        for n in 10..13 {
            world.add_champion(n);
        }
    });
    assert_eq!(robot.check(), Outcome::Published);
}
