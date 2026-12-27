//! What a sheet says it read by approximation is told when it is new, and fails nothing.

use gamedata_publisher::commands::{prove as ask, Asked};
use gamedata_publisher::proof::{prove, Kind, Previous};
use serde_json::{json, Value};

use crate::common::{folder, Robot};
use crate::proof_review::{after, published, Files};
use crate::proof_world::World;

#[test]
fn a_new_reading_by_approximation_is_listed_and_studies_nothing() {
    let mut next = World::new();
    next.kits["probe"]["review"] = json!(["Q: damage: nothing counts in a plain fight"]);
    next.gear["items"][0]["review"] = json!(["Slay: two buffs are taken as one"]);
    // The game moved both records: with nothing moved, a sheet that did is another finding.
    next.english.items.get_mut(&9001).unwrap().description = "Reworded.".to_string();
    let (_, new, reviewed) = after("proof-review-notes", &next, b"two");
    let listed = [
        "champion Probe: Q: damage: nothing counts in a plain fight",
        "item Probe Blade: Slay: two buffs are taken as one",
    ];
    assert_eq!(reviewed.unread, listed);
    assert!(reviewed.problems.is_empty() && reviewed.studied.is_empty() && reviewed.kept.is_empty(), "{reviewed:?}");
    assert!(!new.champions.contains("underStudy") && !new.items.contains("underStudy"));
    let found = prove(&next.base(), Kind::Item, "9001");
    assert!(found.iter().any(|f| !f.sure && f.what.contains("two buffs")), "{found:?}");
}

// Only the number moved: nothing is newly read by approximation.
#[test]
fn a_note_that_only_changed_its_number_is_not_new() {
    let mut first = World::new();
    first.gear["items"][0]["review"] = json!(["Slay: stays ready 2 s"]);
    let mut old = Files::of(&first);
    old.review(None, b"one");
    let (db, folder) = published("proof-review-number", &first, &old);
    let mut next = World::new();
    next.gear["items"][0]["review"] = json!(["Slay: stays ready 3 s"]);
    let reviewed = Files::of(&next).review(Some(&Previous { db: &db, folder: &folder }), b"one");
    assert_eq!(reviewed.unread, Vec::<String>::new());
}

#[test]
fn the_prove_command_answers_what_is_newly_read_by_approximation() {
    let robot = Robot::new("prove-notes");
    robot.check();
    let [published, database] = ["prove-before", "prove-after"].map(|name| {
        let into = folder(name);
        robot.site().lay_out(&robot.manifest(1).files, &into).unwrap();
        into
    });
    let path = database.join("gear.json");
    let mut gear: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    gear["items"][0]["review"] = json!(["Odd: read by approximation"]);
    let id = gear["items"][0]["id"].to_string();
    std::fs::write(&path, serde_json::to_vec(&gear).unwrap()).unwrap();
    let asked = Asked { database, published: Some(published), kind: Some(Kind::Item), id: Some(id), game: None };
    let answer = ask(&asked).unwrap();
    assert_eq!(answer["unread"].as_array().map(Vec::len), Some(1), "{answer}");
    assert!(answer["unread"][0].as_str().unwrap().ends_with("Odd: read by approximation"), "{answer}");
    assert_eq!(answer["failing"], json!([]));
}
