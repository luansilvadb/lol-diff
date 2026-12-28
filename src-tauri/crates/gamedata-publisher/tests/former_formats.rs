//! The folders of an earlier format stay as they were: apps that still read them find them there.
//! The first runs of a new format start from what the one before left.

mod common;

use std::path::{Path, PathBuf};

use gamedata::cdn::format_dir;
use gamedata::SCHEMA;
use gamedata_publisher::files::sha256;
use gamedata_publisher::report::Outcome;
use serde_json::{json, Value};

use common::*;

const FORMER: u32 = SCHEMA - 1;
/// What the proof says of the sheet `counted_before` leaves in the former release.
const LOST: &str = "no longer counts: armor or magic resist, boost Armor";

fn files(folder: &Path, found: &mut Vec<(PathBuf, Vec<u8>)>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().map(Result::unwrap) {
        if entry.path().is_dir() {
            files(&entry.path(), found);
        } else {
            found.push((entry.path(), std::fs::read(entry.path()).unwrap()));
        }
    }
}

/// Everything the site holds of a format.
fn of_format(robot: &Robot, format: u32) -> Vec<(PathBuf, Vec<u8>)> {
    let site = robot.folder.join("site");
    let mut found = Vec::new();
    for folder in [format!("v{format}"), format!("robot/v{format}")] {
        files(&site.join(folder), &mut found);
    }
    found.sort();
    found
}

fn write(path: &Path, content: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn edit_json(path: &Path, change: impl FnOnce(&mut Value)) {
    let mut value: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    change(&mut value);
    write(path, value.to_string().as_bytes());
}

#[test]
fn publishing_cleaning_up_and_rolling_back_never_touch_them() {
    let mut robot = Robot::new("former");
    let site = robot.folder.join("site");
    for format in [FORMER - 1, FORMER] {
        write(&site.join(format!("v{format}/index.json")), format!("{{\"format\":{format},\"release\":1}}\n").as_bytes());
        write(&site.join(format!("v{format}/manifests/1.json")), format!("{{\"format\":{format}}}\n").as_bytes());
        write(&site.join(format!("v{format}/files/0000.json")), b"[1]");
        write(&site.join(format!("robot/v{format}/state.json")), b"{\"pinned\":false,\"rolledBack\":[]}\n");
    }
    let before = [of_format(&robot, FORMER - 1), of_format(&robot, FORMER)];
    assert!(before.iter().all(|folder| folder.len() == 4));
    // The one before does not read: said, and the new format starts from nothing, at release 1.
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release), (Outcome::Published, Some(1)));
    assert!(report.warnings.iter().any(|warning| warning.contains("nothing is compared")), "{:?}", report.warnings);
    // Past the releases that are kept, so that the clean-up runs.
    for release in 2..=12u32 {
        robot.edit(|world| world.price(1001, 300 + release));
        robot.later(1);
        assert_eq!(robot.check(), Outcome::Published);
    }
    assert_eq!(robot.rollback(None).unwrap().outcome, Outcome::RolledBack);
    robot.later(48);
    robot.check();
    assert_eq!([of_format(&robot, FORMER - 1), of_format(&robot, FORMER)], before);
}

/// Publishes once and leaves the site as if that had been the format before. meta.json stays as it
/// is, so the database is byte for byte what the next build makes.
fn published_before(name: &str) -> Robot {
    let robot = Robot::new(name);
    assert_eq!(robot.check(), Outcome::Published);
    let site = robot.folder.join("site");
    let former = site.join(format!("v{FORMER}"));
    std::fs::rename(site.join(format_dir()), &former).unwrap();
    std::fs::rename(site.join("robot").join(format_dir()), site.join(format!("robot/v{FORMER}"))).unwrap();
    for path in [former.join("index.json"), former.join("manifests/1.json")] {
        edit_json(&path, |value| value["format"] = json!(FORMER));
    }
    robot.later(1);
    robot
}

/// Makes the former release count, on the Q of one champion, something no new sheet does.
fn counted_before(robot: &Robot) {
    let former = robot.folder.join(format!("site/v{FORMER}"));
    edit_json(&former.join("manifests/1.json"), |manifest| {
        let listed = manifest["files"].as_array_mut().unwrap();
        let file = listed.iter_mut().find(|file| file["path"] == "kits.json").unwrap();
        let blob = |hash: &str| former.join(format!("files/{hash}.json"));
        let mut kits: Value =
            serde_json::from_slice(&std::fs::read(blob(file["sha256"].as_str().unwrap())).unwrap()).unwrap();
        let abilities = kits["c00"]["abilities"].as_array_mut().unwrap();
        let q = abilities.iter_mut().find(|ability| ability["slot"] == "Q").unwrap();
        q["boosts"] = json!([{ "stat": "Armor", "amount": { "t": [{ "c": [50] }] } }]);
        let bytes = kits.to_string().into_bytes();
        write(&blob(&sha256(&bytes)), &bytes);
        (file["sha256"], file["size"]) = (json!(sha256(&bytes)), json!(bytes.len()));
    });
}

#[test]
fn the_first_run_of_a_format_publishes_it_without_fetching_the_icons_again() {
    let robot = published_before("first-of-format");
    let before = of_format(&robot, FORMER);
    // The same database, and still the first release of this format.
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.exit_code()), (Outcome::Published, Some(1), 0));
    assert!(!report.warnings.iter().any(|warning| warning.contains("format before")), "{:?}", report.warnings);
    let icons = report.icons.unwrap();
    assert_eq!((icons.downloaded, icons.reused, robot.icons_fetched()), (0, 110, 0));
    for file in &robot.manifest(1).files {
        assert!(robot.site().blob(file).is_file(), "{}", file.path);
    }
    assert_eq!(of_format(&robot, FORMER), before);
}

#[test]
fn the_first_run_of_a_format_compares_with_the_last_release_of_the_one_before() {
    let mut robot = published_before("compared-with-former");
    counted_before(&robot);
    robot.edit(|world| world.price(1001, 350));
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release), (Outcome::Published, Some(1)));
    assert_eq!(report.numbers.len(), 1, "{:?}", report.numbers);
    assert_eq!((report.studied.len(), report.exit_code()), (1, 5), "{:?}", report.studied);
    assert!(report.studied[0].contains(LOST), "{:?}", report.studied);
    assert!(robot.stored(1, "kits.json").contains("\"study\":[\"Q\"]"));
}

#[test]
fn what_a_run_was_already_failed_for_is_not_told_again_in_the_new_format() {
    let robot = published_before("told-before");
    counted_before(&robot);
    edit_json(&robot.folder.join(format!("site/robot/v{FORMER}/state.json")), |state| {
        state["sheetsTold"] = json!([format!("champion C00: lost Q: {LOST}")]);
        state["warnedAt"] = json!({ "a b": 1 });
    });
    let carried = robot.state();
    assert_eq!((carried.sheets_told.len(), carried.warned_at.len()), (1, 1));
    // What speaks of the files of the format before stays behind.
    assert!(carried.readers.is_empty() && carried.fingerprint.is_none() && carried.table.is_none());
    let report = robot.try_check().unwrap();
    assert_eq!((report.studied.len(), report.exit_code()), (1, 0), "{:?}", report.studied);
}

#[test]
fn the_lock_of_a_rollback_goes_on_into_the_new_format() {
    let robot = published_before("locked-before");
    edit_json(&robot.folder.join(format!("site/robot/v{FORMER}/state.json")), |state| state["pinned"] = json!(true));
    let before = of_format(&robot, FORMER);
    assert_eq!(robot.check(), Outcome::Held);
    assert!(robot.site().index().unwrap().is_none());
    assert_eq!(robot.approve().unwrap().release, Some(1));
    assert!(!robot.state().pinned);
    assert_eq!(of_format(&robot, FORMER), before);
}
