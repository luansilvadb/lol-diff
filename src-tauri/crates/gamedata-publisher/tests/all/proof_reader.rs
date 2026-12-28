//! A failing sheet gives way to the published one only where the code that reads it is the one
//! that read the published database, whatever the runs in between held or forgot.

use gamedata::cdn::manifest_path;
use gamedata::KITS_FILE;
use gamedata_publisher::files::sha256;
use gamedata_publisher::report::Outcome;
use serde_json::{json, Value};

use crate::common::Robot;

// Release 1 as published, with armor in the Q of C00 that no new reading of it has.
fn armored(name: &str) -> Robot {
    let robot = Robot::new(name);
    assert_eq!(robot.check(), Outcome::Published);
    let site = robot.site();
    let mut manifest = robot.manifest(1);
    let file = manifest.files.iter_mut().find(|file| file.path == KITS_FILE).unwrap();
    let mut kits: Value = serde_json::from_slice(&std::fs::read(site.blob(file)).unwrap()).unwrap();
    let abilities = kits["c00"]["abilities"].as_array_mut().unwrap();
    let q = abilities.iter_mut().find(|ability| ability["slot"] == "Q").unwrap();
    // A whole boost: a sheet that does not read is never put back.
    q["boosts"] = json!([{ "stat": "Armor", "amount": { "t": [{ "c": [30.0] }] }, "ally": false }]);
    let bytes = serde_json::to_vec(&kits).unwrap();
    (file.sha256, file.size) = (sha256(&bytes), bytes.len() as u64);
    std::fs::create_dir_all(site.blob(file).parent().unwrap()).unwrap();
    std::fs::write(site.blob(file), bytes).unwrap();
    std::fs::write(site.join(&manifest_path(1)), serde_json::to_vec(&manifest).unwrap()).unwrap();
    robot
}

// A champion's health moves the database and no sheet of C00.
fn next(robot: &mut Robot, health: u32) -> Outcome {
    robot.later(1);
    robot.edit(|world| world.champions.get_mut("C01").unwrap()["stats"]["hp"] = json!(health));
    robot.check()
}

fn kept(robot: &Robot, release: u32) -> bool {
    robot.stored(release, KITS_FILE).contains(r#""stat":"Armor""#)
}

fn forget_reader(robot: &Robot) {
    let path = robot.site().robot("state.json");
    let mut state: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(state.as_object_mut().unwrap().remove("readers").is_some(), "{state}");
    std::fs::write(path, serde_json::to_vec(&state).unwrap()).unwrap();
}

#[test]
fn a_source_that_did_not_read_does_not_pass_for_a_change_of_our_code() {
    let mut robot = armored("reader-forgotten");
    robot.later(1);
    robot.garble("latest/en-US/champions.json", "<html>");
    assert_eq!(robot.check(), Outcome::Held);
    assert_eq!(robot.state().fingerprint, None);
    assert_eq!(next(&mut robot, 601), Outcome::Published);
    assert!(kept(&robot, 2), "the published sheet comes back");
}

// The new code's build was held: the published database is still the one the old code read.
#[test]
fn a_build_held_under_new_code_does_not_pass_it_for_the_one_that_read_the_published() {
    let mut robot = armored("reader-held");
    robot.ids.builder = "builder-2".into();
    robot.later(1);
    robot.edit(|world| world.price(1001, 3000));
    assert_eq!(robot.check(), Outcome::Held);
    next(&mut robot, 601);
    robot.approve().unwrap();
    assert!(!kept(&robot, 2), "what our code changed goes out");
    assert_eq!(robot.state().readers[&2], "builder-2");
}

#[test]
fn a_rollback_brings_back_who_read_the_older_release() {
    let mut robot = armored("reader-rollback");
    robot.ids.builder = "builder-2".into();
    assert_eq!(next(&mut robot, 601), Outcome::Published);
    robot.rollback(None).unwrap();
    let readers = robot.state().readers;
    assert_eq!((&*readers[&2], &*readers[&3]), ("builder-2", "builder-1"));
}

#[test]
fn a_state_from_before_the_reader_was_kept_reads_and_learns_it() {
    let mut robot = armored("reader-old");
    forget_reader(&robot);
    assert_eq!(next(&mut robot, 601), Outcome::Published);
    assert!(kept(&robot, 2), "with nothing held, what was judged last is what is published");
    assert_eq!(robot.state().readers[&2], "builder-1");
    // With something held it cannot be told, and no sheet comes back.
    let mut held = armored("reader-old-held");
    held.later(1);
    held.edit(|world| world.price(1001, 3000));
    assert_eq!(held.check(), Outcome::Held);
    forget_reader(&held);
    held.ids.builder = "builder-2".into();
    next(&mut held, 601);
    held.approve().unwrap();
    assert!(!kept(&held, 2));
}
