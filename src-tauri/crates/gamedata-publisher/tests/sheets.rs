//! A champion or two without a combat sheet is told in the summary; more than one in twenty holds
//! the data until it is approved.

mod common;

use std::collections::HashMap;

use gamedata::cdn::codes;
use gamedata_publisher::report::{markdown, Outcome};

use common::*;

// Twenty champions: one of them is one in twenty.
fn roster(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.edit(|world| (10..20).for_each(|n| world.add_champion(n)));
    robot
}

// The reading of a sheet needs the passive the record points to.
fn lose_sheets(files: &mut HashMap<String, String>, champions: &[&str]) {
    for champion in champions {
        let end = format!("/{champion}.bin.json");
        let url = files.keys().find(|url| url.ends_with(&end)).unwrap().clone();
        let text = files[&url].replace("mCharacterPassiveSpell", "mGone");
        files.insert(url, text);
    }
}

#[test]
fn one_champion_in_twenty_without_a_sheet_is_published_and_told() {
    let mut robot = roster("sheets-one");
    robot.export(|files| lose_sheets(files, &["c00"]));
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release), (Outcome::Published, Some(1)));
    // The world has no records of shards and spells, which are told too and hold nothing.
    let champions: Vec<&String> = report.sheets.missing.iter().filter(|who| who.starts_with("champion ")).collect();
    assert_eq!(champions, ["champion C00"]);
    assert!(report.warnings.iter().any(|line| line.starts_with("champion C00: no combat sheet: ")), "{:?}", report.warnings);
    let summary = markdown(&report);
    assert!(summary.contains("### No combat sheet (") && summary.contains("\n- champion C00\n"), "{summary}");
    let kits = robot.stored(1, "kits.json");
    assert!(!kits.contains("\"c00\"") && kits.contains("\"c01\""));
}

#[test]
fn more_champions_without_a_sheet_hold_the_data_until_approved() {
    let mut robot = roster("sheets-many");
    assert_eq!(robot.check(), Outcome::Published);
    robot.export(|files| lose_sheets(files, &["c00", "c01"]));
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, Some(1), true));
    assert_eq!(robot.codes(), [codes::SHEETS_MISSING]);
    assert_eq!(robot.approve().unwrap().release, Some(2));
}

#[test]
fn the_first_publication_is_held_for_missing_sheets_too() {
    let mut robot = roster("sheets-first");
    robot.export(|files| lose_sheets(files, &["c00", "c01"]));
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, None, true));
    assert_eq!(robot.approve().unwrap().release, Some(1));
}
