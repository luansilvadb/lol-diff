//! The folders of an earlier format stay as they were: apps that still read them find them there.

mod common;

use std::path::Path;

use gamedata_publisher::report::Outcome;

use common::*;

const FORMER: [(&str, &str); 4] = [
    ("v6/index.json", "{\"format\":6,\"release\":1}\n"),
    ("v6/manifests/1.json", "{\"format\":6}\n"),
    ("v6/files/0000.json", "[1]"),
    ("robot/v6/state.json", "{\"pinned\":false,\"rolledBack\":[]}\n"),
];

fn files(folder: &Path, site: &Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().map(Result::unwrap) {
        if entry.path().is_dir() {
            files(&entry.path(), site, found);
        } else {
            let name = entry.path().strip_prefix(site).unwrap().to_string_lossy().replace('\\', "/");
            found.push((name, std::fs::read_to_string(entry.path()).unwrap()));
        }
    }
}

fn former(site: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for folder in ["v6", "robot/v6"] {
        files(&site.join(folder), site, &mut found);
    }
    found.sort();
    found
}

#[test]
fn publishing_cleaning_up_and_rolling_back_never_touch_them() {
    let mut robot = Robot::new("former");
    let site = robot.folder.join("site");
    for (path, content) in FORMER {
        let path = site.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    let before = former(&site);
    assert_eq!(before.len(), FORMER.len());
    // The new format starts from nothing, at release 1.
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release), (Outcome::Published, Some(1)));
    // Past the releases that are kept, so that the clean-up runs.
    for release in 2..=12u32 {
        robot.edit(|world| world.price(1001, 300 + release));
        robot.later(1);
        assert_eq!(robot.check(), Outcome::Published);
    }
    assert_eq!(robot.rollback(None).unwrap().outcome, Outcome::RolledBack);
    robot.later(48);
    robot.check();
    assert_eq!(former(&site), before);
}
