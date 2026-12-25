//! What held builds leave on the site: beside the releases, only the files of the one that waits.

mod common;

use std::collections::BTreeSet;

use gamedata::cdn::{file_name, FileEntry};
use gamedata_publisher::report::Outcome;
use serde_json::json;

use common::*;

fn stored(robot: &Robot) -> BTreeSet<String> {
    let files = std::fs::read_dir(robot.folder.join("site/v7/files")).unwrap();
    files.map(|file| file.unwrap().file_name().to_string_lossy().into_owned()).collect()
}

/// The files the kept releases and the stored build name.
fn named(robot: &Robot) -> BTreeSet<String> {
    let releases = robot.site().releases().unwrap();
    let mut files: Vec<FileEntry> = releases.into_iter().flat_map(|release| robot.manifest(release).files).collect();
    if let Ok(text) = std::fs::read(robot.folder.join("site/robot/v7/held.json")) {
        let held: serde_json::Value = serde_json::from_slice(&text).unwrap();
        files.extend(serde_json::from_value::<Vec<FileEntry>>(held["files"].clone()).unwrap());
    }
    files.iter().map(file_name).collect()
}

/// Every file of the release is there and whole.
fn complete(robot: &Robot, release: u32) {
    let folder = robot.folder.join(format!("laid-out-{release}"));
    robot.site().lay_out(&robot.manifest(release).files, &folder).unwrap();
}

/// A candidate held for a price, with a champion only it has when `champion` says so.
fn candidate(robot: &mut Robot, price: u32, champion: Option<u32>) {
    robot.edit(|world| {
        world.price(1001, price);
        world.champions.retain(|id, _| id.as_str() < "C10");
        champion.into_iter().for_each(|n| world.add_champion(n));
        world.items.get_mut(&1001).unwrap().as_object_mut().unwrap().remove("into");
    });
    robot.later(1);
    robot.check();
    assert_eq!(robot.index().held.map(|held| held.patch), Some("15.1.1".into()));
}

#[test]
fn a_new_candidate_takes_along_what_only_the_previous_one_used() {
    let mut robot = Robot::new("held-series");
    robot.check();
    for (price, champion) in [(3000, Some(10)), (4000, Some(11)), (5000, None), (6000, Some(12))] {
        candidate(&mut robot, price, champion);
        assert_eq!(stored(&robot), named(&robot), "candidate priced {price}");
    }
    robot.approve().unwrap();
    complete(&robot, 1);
    complete(&robot, 2);
    assert!(robot.stored(2, "champions.json").contains("C12"));
    assert_eq!(stored(&robot), named(&robot));
    assert_eq!(robot.check(), Outcome::Unchanged);
}

#[test]
fn what_a_release_or_a_rollback_needs_is_never_taken() {
    let mut robot = Robot::new("held-rollback");
    robot.check();
    robot.edit(|world| world.add_champion(10));
    assert_eq!(robot.check(), Outcome::Published);
    candidate(&mut robot, 3000, Some(11));
    candidate(&mut robot, 4000, Some(12));
    robot.rollback(None).unwrap();
    assert_eq!(stored(&robot), named(&robot));
    for price in [5000, 6000] {
        candidate(&mut robot, price, Some(13));
        assert_eq!(stored(&robot), named(&robot));
        (1..=3).for_each(|release| complete(&robot, release));
    }
    robot.approve().unwrap();
    complete(&robot, 4);
    assert_eq!(stored(&robot), named(&robot));
    robot.rollback(Some(2)).unwrap();
    complete(&robot, 5);
    assert_eq!(stored(&robot), named(&robot));
}

#[test]
fn a_candidate_that_is_dropped_takes_its_files_too() {
    let mut robot = Robot::new("held-dropped");
    robot.check();
    let released = stored(&robot);
    // Broken by a hard rule: nothing is stored in its place.
    candidate(&mut robot, 3000, Some(10));
    robot.edit(|world| {
        world.champions.remove("C10");
        world.items.get_mut(&1001).unwrap()["into"] = json!(["9999"]);
    });
    robot.check();
    assert_eq!(stored(&robot), released);
    // A source stops reading.
    candidate(&mut robot, 3000, Some(10));
    robot.garble("items.cdtb.bin.json", "<html>");
    robot.check();
    assert_eq!(robot.codes(), ["source-unreadable"]);
    assert_eq!(stored(&robot), released);
    // The sources go back to what is published.
    candidate(&mut robot, 3000, Some(10));
    robot.edit(|world| {
        world.price(1001, 300);
        world.champions.remove("C10");
    });
    assert_eq!((robot.check(), stored(&robot)), (Outcome::Unchanged, released));
}
