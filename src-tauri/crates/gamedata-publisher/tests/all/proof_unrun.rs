//! A round in which the proof breaks: published all the same, never quietly, and nothing the
//! proof remembered is lost.

use gamedata::cdn::manifest_path;
use gamedata::GEAR_FILE;
use gamedata_publisher::files::sha256;
use gamedata_publisher::proof::Previous;
use gamedata_publisher::report::{text, Outcome, Report};
use serde_json::{json, Value};

use crate::common::Robot;
use crate::proof_review::{published, Files};
use crate::proof_world::{hit, World};

// A published gear.json without one of its lists reads as a database and not as the proof does.
fn break_published(robot: &Robot, release: u32) {
    let site = robot.site();
    let mut manifest = robot.manifest(release);
    let file = manifest.files.iter_mut().find(|file| file.path == GEAR_FILE).unwrap();
    let mut gear: Value = serde_json::from_slice(&std::fs::read(site.blob(file)).unwrap()).unwrap();
    gear.as_object_mut().unwrap().remove("spells");
    let bytes = serde_json::to_vec(&gear).unwrap();
    (file.sha256, file.size) = (sha256(&bytes), bytes.len() as u64);
    std::fs::create_dir_all(site.blob(file).parent().unwrap()).unwrap();
    std::fs::write(site.blob(file), bytes).unwrap();
    std::fs::write(site.join(&manifest_path(release)), serde_json::to_vec(&manifest).unwrap()).unwrap();
}

// A champion's health moves the database and no sheet.
fn next(robot: &mut Robot, health: u32) -> Report {
    robot.later(1);
    robot.edit(|world| world.champions.get_mut("C00").unwrap()["stats"]["hp"] = json!(health));
    robot.try_check().unwrap()
}

// The first section after the headline.
fn first_section(report: &Report) -> String {
    text(report).lines().skip(1).take(2).collect::<Vec<_>>().join("\n")
}

fn warned(report: &Report) -> bool {
    first_section(report).contains("WITHOUT being checked") && first_section(report).contains("spells")
}

#[test]
fn a_proof_that_breaks_publishes_and_fails_the_run_each_time_it_appears() {
    let mut robot = Robot::new("unproved");
    assert_eq!(robot.check(), Outcome::Published);
    break_published(&robot, 1);
    let report = next(&mut robot, 601);
    assert_eq!((report.outcome, report.release, report.exit_code()), (Outcome::Published, Some(2), 5));
    assert!(warned(&report), "{}", text(&report));
    // What was remembered of the sheets goes on with them.
    let kits = |release| serde_json::from_str::<Value>(&robot.stored(release, "kits.json")).unwrap();
    assert!(kits(1)["c00"]["proof"]["record"].is_string());
    assert_eq!(kits(2)["c00"]["proof"], kits(1)["c00"]["proof"]);
    // The same cause again: said, and the run does not fail for it twice.
    break_published(&robot, 2);
    let report = next(&mut robot, 602);
    assert_eq!((report.release, report.exit_code()), (Some(3), 0));
    assert!(warned(&report), "{}", text(&report));
    // Gone, then back: news again.
    let report = next(&mut robot, 603);
    assert_eq!((report.release, report.exit_code()), (Some(4), 0));
    assert!(!text(&report).contains("WITHOUT being checked"), "{}", text(&report));
    break_published(&robot, 4);
    assert_eq!(next(&mut robot, 604).exit_code(), 5);
}

// Nothing in the words speaks of the armor, so only what the published sheet counted can miss it.
fn armored() -> World {
    let mut world = World::new();
    world.q("probe")["boosts"] = json!([{ "stat": "Armor", "amount": { "t": [{ "c": [30.0] }] }, "conditional": false }]);
    world
}

#[test]
fn what_went_out_unchecked_is_still_told_by_the_next_proof() {
    let first = armored();
    let mut proven = Files::of(&first);
    proven.review(None, b"one");
    let (db, folder) = published("unrun-proven", &first, &proven);
    // Without a proof the heal and the armor go, and a champion comes with no heal.
    let mut broken = World::new();
    broken.q("probe")["hits"] = json!([hit("Magic")]);
    broken.add_champion("Fresh");
    broken.q("fresh")["hits"] = json!([hit("Magic")]);
    let mut unchecked = Files::of(&broken);
    unchecked.carry(&Previous { db: &db, folder: &folder });
    let memory = unchecked.kits()["probe"]["proof"].clone();
    assert_eq!((&memory["unchecked"], &memory["gaps"]), (&json!(true), &json!([])));
    assert!(memory["held"]["Q"].to_string().contains("boost Armor"), "{memory}");
    // The proof runs again, on the same sheets.
    let (db, folder) = published("unrun-after", &broken, &unchecked);
    let reviewed = Files::of(&broken).review(Some(&Previous { db: &db, folder: &folder }), b"one");
    // Neither goes back to a sheet that nothing had checked.
    assert_eq!((reviewed.kept.len(), reviewed.studied.len()), (0, 2), "{reviewed:?}");
    let told = reviewed.studied.join("\n");
    for expected in ["champion Probe", "healing", "no longer counts: ", "boost Armor", "champion Fresh"] {
        assert!(told.contains(expected), "{expected}: {told}");
    }
}

#[test]
fn a_mark_of_study_stays_through_a_round_without_proof() {
    let mut first = World::new();
    first.q("probe")["hits"] = json!([hit("Magic")]);
    first.kits["probe"]["proof"] = json!({ "gaps": [], "study": ["Q"] });
    let (db, folder) = published("unrun-study", &first, &Files::of(&first));
    let mut next = World::new();
    next.q("probe")["hits"] = json!([hit("Magic")]);
    let mut files = Files::of(&next);
    files.carry(&Previous { db: &db, folder: &folder });
    let champions: Value = serde_json::from_str(&files.champions).unwrap();
    assert_eq!(champions[0]["underStudy"], json!(["Q"]));
    // The sheet did not move: its memory goes on as it was.
    assert_eq!(files.kits()["probe"]["proof"], first.kits["probe"]["proof"]);
}

// The published database of today: no sheet remembers anything.
#[test]
fn a_sheet_that_changed_unchecked_over_no_memory_is_never_taken_for_known() {
    let mut first = World::new();
    first.q("probe")["hits"] = json!([hit("Magic")]);
    let (db, folder) = published("unrun-bare", &first, &Files::of(&first));
    let mut changed = armored();
    changed.q("probe")["hits"] = json!([hit("Magic")]);
    let mut unchecked = Files::of(&changed);
    unchecked.carry(&Previous { db: &db, folder: &folder });
    // A second round without proof keeps the mark.
    let (db, folder) = published("unrun-bare-twice", &changed, &unchecked);
    let mut again = Files::of(&changed);
    again.carry(&Previous { db: &db, folder: &folder });
    assert_eq!(again.kits()["probe"]["proof"]["unchecked"], json!(true));
    let (db, folder) = published("unrun-bare-after", &changed, &again);
    let reviewed = Files::of(&changed).review(Some(&Previous { db: &db, folder: &folder }), b"one");
    let told = reviewed.studied.join("\n");
    assert!(told.contains("champion Probe") && told.contains("healing"), "{reviewed:?}");
}
