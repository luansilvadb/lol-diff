//! The table of pairs: made from the usual builds that are written beside it, or not at all.

mod common;

use std::cell::RefCell;

use coach::draft::DraftTable;
use gamedata_builder::database::{build_database, Options};
use gamedata_builder::draft::make;
use gamedata_builder::typical::{self, Sources};
use gamedata_builder::Error;

use common::*;

#[test]
fn the_pairs_are_worked_out_from_the_usual_builds_of_the_same_database() {
    let out = folder("draft-sources");
    let given = RefCell::new(Vec::new());
    let pairs = |files: &Sources, typical: &[u8]| {
        given.borrow_mut().extend([files.kits.to_vec(), typical.to_vec()]);
        Ok(b"the pairs".to_vec())
    };
    let usual = |_: &Sources| Ok(b"the usual builds".to_vec());
    let options = Options { typical: &usual, draft: &pairs, ..options(&out, false) };
    build_database(&network(), &options, &|_| {}).unwrap();
    assert_eq!(given.into_inner(), [std::fs::read(out.join("kits.json")).unwrap(), b"the usual builds".to_vec()]);
    assert_eq!(std::fs::read(out.join("draft.json")).unwrap(), b"the pairs");
}

#[test]
fn without_the_pairs_nothing_is_written() {
    let out = folder("draft-failed");
    let pairs = |_: &Sources, _: &[u8]| Err(Error::Data("no pairs".into()));
    assert!(build_database(&network(), &Options { draft: &pairs, ..options(&out, false) }, &|_| {}).is_err());
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
}

#[test]
fn even_a_world_of_one_champion_gets_its_pairs() {
    let out = folder("draft-made");
    build_database(&network(), &options(&out, false), &|_| {}).unwrap();
    let [champions, kits, gear] =
        ["champions.json", "kits.json", "gear.json"].map(|file| std::fs::read(out.join(file)).unwrap());
    let files = Sources { champions: &champions, kits: &kits, gear: &gear };
    let usual = typical::make(&files, 1, &|_| {}).unwrap();
    let table: DraftTable = serde_json::from_slice(&make(&files, &usual, 2).unwrap()).unwrap();
    assert!(table.is_whole() && table.picks.iter().any(|pick| pick.champion == "Ahri"));
}
