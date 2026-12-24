//! A source that did not read and reads again: its hold ends, however the run goes on.

mod common;

use gamedata_builder::source::{DDRAGON, FORK, MERAKI};
use gamedata_publisher::report::Outcome;
use serde_json::json;

use common::*;

// Broken, mended and broken again within the day: the second failure is still waiting.
fn waiting(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.check();
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    robot.later(1);
    robot.edit(|_| {});
    assert_eq!(robot.check(), Outcome::Unchanged);
    robot.later(1);
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::StillHeld);
    robot.later(1);
    robot
}

fn break_icon(robot: &Robot, broken: bool) {
    *robot.network.broken.lock().unwrap() = broken.then(|| "/item/1001.png".to_string());
}

fn unlist(robot: &mut Robot, url: &str) {
    assert!(robot.network.files.get_mut().unwrap().remove(url).is_some(), "{url}");
}

// The exit codes that are not 0 of the runs of the next two days.
fn failures(robot: &Robot) -> Vec<u8> {
    let run = |_| {
        robot.later(1);
        robot.try_check().unwrap().outcome.exit_code()
    };
    (0..48).map(run).filter(|&code| code != 0).collect()
}

#[test]
fn a_mended_source_ends_its_hold_though_icons_of_the_new_patch_are_missing() {
    let mut robot = waiting("mended-icons");
    robot.edit(|world| world.version = "15.2.1".into());
    break_icon(&robot, true);
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!((robot.index().held, robot.state().held.is_none()), (None, true));
    assert_eq!(failures(&robot), [4], "only for the icons");
}

#[test]
fn data_that_could_not_be_assembled_ends_its_hold_the_same_way() {
    let mut robot = Robot::new("mended-data");
    robot.check();
    robot.edit(|world| world.champions.get_mut("C00").unwrap()["key"] = json!("x"));
    assert_eq!(robot.check(), Outcome::Held);
    assert_eq!(robot.codes(), ["source-unreadable"]);
    robot.edit(|world| {
        world.champions.get_mut("C00").unwrap()["key"] = json!("100");
        world.version = "15.2.1".into();
    });
    break_icon(&robot, true);
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!(robot.index().held, None);
}

#[test]
fn a_mended_source_ends_its_hold_though_a_later_one_is_down() {
    let mut robot = waiting("mended-offline");
    robot.edit(|_| {});
    unlist(&mut robot, &format!("{MERAKI}/items.json"));
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!(robot.index().held, None);
    assert_eq!(failures(&robot), [4]);
}

#[test]
fn a_source_that_was_not_read_again_keeps_its_hold() {
    let mut robot = waiting("mended-not");
    unlist(&mut robot, &format!("{FORK}/champions.json"));
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!(robot.codes(), ["source-unreadable"]);
    // Nor is it by a run that gets no further than an earlier file.
    unlist(&mut robot, &format!("{DDRAGON}/cdn/15.1.1/data/en_US/item.json"));
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!(robot.codes(), ["source-unreadable"]);
}

#[test]
fn the_list_of_versions_is_mended_as_soon_as_it_reads() {
    let mut robot = Robot::new("mended-versions");
    robot.check();
    let versions = format!("{DDRAGON}/api/versions.json");
    robot.network.files.get_mut().unwrap().insert(versions, "<html>".into());
    assert_eq!(robot.check(), Outcome::Held);
    robot.edit(|_| {});
    unlist(&mut robot, &format!("{DDRAGON}/cdn/15.1.1/data/en_US/championFull.json"));
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!(robot.index().held, None);
}

#[test]
fn what_was_held_before_the_source_broke_is_not_announced_again() {
    let mut robot = Robot::new("mended-episode");
    robot.check();
    robot.edit(|world| {
        world.version = "15.2.1".into();
        world.price(1001, 3000);
    });
    assert_eq!(robot.check(), Outcome::Held);
    let since = robot.index().held.unwrap().since;
    robot.later(1);
    robot.garble("champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    robot.later(30);
    robot.edit(|world| world.version = "15.3.1".into());
    break_icon(&robot, true);
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!(robot.index().held, None);
    robot.later(1);
    break_icon(&robot, false);
    assert_eq!(robot.check(), Outcome::StillHeld);
    assert_eq!(robot.index().held.unwrap().since, since);
}
