//! Each rule about the table of pairs: broken, nobody gets it.

mod common;

use gamedata_publisher::validate::{read, Database, Reasons};
use serde_json::{json, Value};

use common::Sample;

fn hard(sample: &Sample, edit: impl FnOnce(&mut Database)) -> Vec<String> {
    let mut db = sample.database();
    edit(&mut db);
    sample.hard(&db)
}

#[test]
fn every_pair_has_its_number_and_every_usual_build_its_pairs() {
    let sample = Sample::new("draft-whole");
    assert_eq!(hard(&sample, |_| {}), [""; 0]);
    let broken = ["table-broken"];
    assert_eq!(hard(&sample, |db| drop(db.draft["against"][0].as_array_mut().unwrap().pop())), broken);
    let gone = hard(&sample, |db| {
        for pick in db.draft["picks"].as_array_mut().unwrap() {
            if pick["lane"] == "JUNGLE" {
                pick["lane"] = json!("TOP");
            }
        }
    });
    assert_eq!(gone, broken);
}

#[test]
fn a_release_from_before_there_were_pairs_still_reads_and_a_candidate_without_them_does_not_go_out() {
    let sample = Sample::new("draft-missing");
    std::fs::remove_file(sample.folder.join("draft.json")).unwrap();
    let db = read(&sample.folder, &mut Reasons::default()).expect("the other files are there");
    assert_eq!(db.draft, Value::Null);
    assert_eq!(sample.hard(&db), ["unreadable"]);
}
