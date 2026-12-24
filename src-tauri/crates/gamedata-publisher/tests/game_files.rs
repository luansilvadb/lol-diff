//! The game's files: a folder per patch, one file per champion and a listing that stands for them.

mod common;

use gamedata_publisher::report::Outcome;
use serde_json::json;

use common::*;

fn unlist(robot: &mut Robot, part: &str) {
    let files = robot.network.files.get_mut().unwrap();
    let before = files.len();
    files.retain(|url, _| !url.contains(part));
    assert!(files.len() < before, "{part}");
}

#[test]
fn a_patch_whose_game_files_are_not_up_yet_waits_and_then_is_published() {
    let mut robot = Robot::new("game-patch-late");
    robot.check();
    robot.edit(|world| world.version = "15.2.1".into());
    unlist(&mut robot, "/15.2/");
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert!(matches!(report.outcome, Outcome::SourcesDown { .. }), "{:?}", report.outcome);
    assert!(report.warnings[0].contains(&listing_url("15.2")), "{:?}", report.warnings);
    assert_eq!((robot.index().patch.as_str(), robot.index().held), ("15.1.1", None));
    robot.later(24);
    assert_eq!(robot.check().exit_code(), 4);
    robot.edit(|_| {});
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Published);
}

#[test]
fn a_champion_file_that_changes_is_seen_through_the_listing() {
    let mut robot = Robot::new("game-changed");
    robot.check();
    robot.edit(|world| {
        let mut file = champion_file();
        file["tacticalInfo"]["damageType"] = json!("kPhysical");
        world.game.changed.insert("100".into(), file);
    });
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Published);
    assert!(robot.stored(2, "champions.json").contains(r#""damageType":"AD""#));
}

#[test]
fn a_champion_without_a_file_is_published_with_a_warning_and_several_wait() {
    let mut robot = Robot::new("game-missing");
    robot.edit(|world| {
        world.game.missing.insert("100".into());
    });
    let report = robot.try_check().unwrap();
    assert_eq!(report.outcome, Outcome::Published);
    let warned = report.warnings.iter().any(|w| w == "CommunityDragon has no champion file for C00 (100)");
    assert!(warned, "{:?}", report.warnings);
    // One in twenty, and one at least: two of ten is a folder still being filled.
    robot.edit(|world| {
        world.game.missing.insert("101".into());
    });
    robot.later(1);
    assert!(matches!(robot.check(), Outcome::SourcesDown { .. }));
    assert_eq!(robot.index().release, 1);
}

#[test]
fn a_listed_champion_file_that_does_not_come_is_an_outage() {
    let mut robot = Robot::new("game-down");
    robot.check();
    robot.edit(|world| world.revision += 1);
    unlist(&mut robot, &champion_file_url("15.1", "105"));
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert!(matches!(report.outcome, Outcome::SourcesDown { .. }), "{:?}", report.outcome);
    assert_eq!(robot.index().held, None);
}

// The files are asked for side by side: a hold must not end and begin anew at every run.
#[test]
fn champion_files_that_stay_unreadable_are_one_problem() {
    let mut robot = Robot::new("game-unreadable");
    robot.check();
    robot.edit(|world| {
        for n in 100..110 {
            world.game.changed.insert(n.to_string(), json!({ "tacticalInfo": null }));
        }
    });
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.approvable), (Outcome::Held, false));
    assert_eq!(robot.codes(), ["source-unreadable"]);
    assert!(report.reasons[0].detail.contains(&champions_folder("15.1")), "{:?}", report.reasons);
    let since = robot.index().held.unwrap().since;
    for hour in 0..50 {
        robot.later(1);
        assert_eq!(robot.check(), Outcome::StillHeld, "hour {hour}");
    }
    assert_eq!(robot.index().held.unwrap().since, since);
}
