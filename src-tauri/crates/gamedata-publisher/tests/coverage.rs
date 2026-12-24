//! Optional data that goes missing: a source that arrives and says less than it did. Nothing
//! else looks wrong, so it must not go out by itself.

mod common;

use gamedata_builder::source::MERAKI;
use gamedata_publisher::report::Outcome;
use serde_json::Value;

use common::*;

const FILES: [&str; 3] = ["champions.json", "championrates.json", "items.json"];

fn published(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.edit(World::add_meraki);
    assert_eq!(robot.check(), Outcome::Published);
    robot.later(1);
    robot
}

fn empty(world: &mut World, file: &str) {
    let none = Meraki::default();
    match file {
        "champions.json" => world.meraki.champions = none.champions,
        "championrates.json" => world.meraki.rates = none.rates,
        _ => world.meraki.items = none.items,
    }
}

fn null(world: &mut World, file: &str) {
    let entries = match file {
        "champions.json" => &mut world.meraki.champions,
        "championrates.json" => &mut world.meraki.rates["data"],
        _ => &mut world.meraki.items,
    };
    entries.as_object_mut().unwrap().values_mut().for_each(|entry| *entry = Value::Null);
}

#[test]
fn a_meraki_file_that_arrives_empty_holds_the_build_until_approved() {
    for (index, file) in FILES.into_iter().enumerate() {
        let mut robot = published(&format!("coverage-empty-{index}"));
        robot.edit(|world| empty(world, file));
        let report = robot.try_check().unwrap();
        assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, Some(1), true), "{file}");
        assert_eq!(robot.codes(), ["coverage-lost"], "{file}: {:?}", report.reasons);
        assert_eq!(robot.approve().unwrap().release, Some(2), "{file}");
    }
}

#[test]
fn a_meraki_file_of_null_entries_does_not_read() {
    for (index, file) in FILES.into_iter().enumerate() {
        let mut robot = published(&format!("coverage-null-{index}"));
        robot.edit(|world| null(world, file));
        let report = robot.try_check().unwrap();
        assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, Some(1), false), "{file}");
        assert_eq!(robot.codes(), ["source-unreadable"], "{file}");
        let detail = &report.reasons[0].detail;
        assert!(detail.contains(&format!("{MERAKI}/{file}")) && detail.contains("such as"), "{detail}");
    }
}

#[test]
fn champions_and_items_meraki_does_not_list_yet_are_no_loss() {
    let mut robot = published("coverage-new");
    robot.edit(|world| {
        world.version = "15.2.1".into();
        for n in 10..13 {
            world.add_champion(n);
        }
    });
    assert_eq!(robot.check(), Outcome::Published);
}
