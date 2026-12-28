//! A champion or two without a combat sheet is told in the summary; more than one in twenty holds
//! the data until it is approved.

mod common;

use std::collections::HashMap;

use gamedata::cdn::{codes, manifest_path};
use gamedata_publisher::files::sha256;
use gamedata_publisher::report::{markdown, Outcome, EXIT_SHEETS};
use serde_json::{json, Value};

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

fn served<'a>(files: &'a mut HashMap<String, String>, end: &str) -> &'a mut String {
    files.iter_mut().find(|(url, _)| url.ends_with(end)).unwrap().1
}

// A hit of 100 magic damage for the Q of the first champion: the fake world's records give none.
fn arm(files: &mut HashMap<String, String>) {
    let bin = served(files, "/c00.bin.json");
    let mut file: Value = serde_json::from_str(bin).unwrap();
    let spell = &mut file["Characters/C00/Spells/C00Q"]["mSpell"];
    spell["mClientData"]["mTooltipData"]["mLocKeys"] = json!({ "keyTooltip": "c00q_tip" });
    spell["DataValues"] = json!([{ "name": "Damage", "values": [0, 100, 100, 100, 100, 100, 100] }]);
    *bin = file.to_string();
    let strings = served(files, "en_us/data/menu/en_us/lol.stringtable.json");
    let mut table: Value = serde_json::from_str(strings).unwrap();
    table["entries"]["c00q_tip"] = json!("Deals <magicDamage>@Damage@ magic damage</magicDamage>.");
    *strings = table.to_string();
}

// The published sheets as an older code would have read them: that hit ten times as large.
fn read_before(robot: &Robot) {
    let mut manifest = robot.manifest(1);
    let mut kits: Value = serde_json::from_str(&robot.stored(1, "kits.json")).unwrap();
    kits["c00"]["abilities"][1]["hits"][0]["formula"] = json!({ "t": [{ "c": [1000.0] }] });
    let bytes = serde_json::to_vec(&kits).unwrap();
    let entry = manifest.files.iter_mut().find(|file| file.path == "kits.json").unwrap();
    (entry.sha256, entry.size) = (sha256(&bytes), bytes.len() as u64);
    std::fs::write(robot.site().blob(entry), bytes).unwrap();
    std::fs::write(robot.site().join(&manifest_path(1)), serde_json::to_vec(&manifest).unwrap()).unwrap();
}

// Release 1 from another code, which read one hit otherwise.
fn reread(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.export(arm);
    assert_eq!(robot.check(), Outcome::Published);
    read_before(&robot);
    robot.ids.builder = "builder-2".into();
    robot.later(1);
    robot
}

#[test]
fn a_sheet_that_jumped_with_our_code_is_published_and_the_run_says_so() {
    let robot = reread("sheets-our-code");
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.exit_code()), (Outcome::Published, Some(2), EXIT_SHEETS));
    assert_eq!(report.jumped, ["C00 Q: 1 hits for 1000 -> 1 hits for 100"]);
    assert!(markdown(&report).contains("jumped with our code"));
}

#[test]
fn a_sheet_that_jumped_with_the_games_data_moved_is_held() {
    let mut robot = reread("sheets-game-moved");
    robot.export(|files| served(files, "/c00.bin.json").push(' '));
    assert_eq!(robot.check(), Outcome::Held);
    assert_eq!(robot.codes(), [codes::SHEET_JUMP]);
}

#[test]
fn the_first_publication_is_held_for_missing_sheets_too() {
    let mut robot = roster("sheets-first");
    robot.export(|files| lose_sheets(files, &["c00", "c01"]));
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, None, true));
    assert_eq!(robot.approve().unwrap().release, Some(1));
}
