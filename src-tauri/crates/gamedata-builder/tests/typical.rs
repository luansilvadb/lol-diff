//! The table of usual builds: made from the very sheets that are written, or not at all.

mod common;

use std::cell::RefCell;

use coach::Typical;
use gamedata_builder::database::{build_database, Options};
use gamedata_builder::typical::{make, Sources};
use gamedata_builder::Error;

use common::*;

#[test]
fn the_table_is_worked_out_from_the_files_that_are_written() {
    let out = folder("table-sources");
    let given = RefCell::new(Vec::new());
    let table = |files: &Sources| {
        given.borrow_mut().extend([files.champions, files.kits, files.gear, files.tested].map(<[u8]>::to_vec));
        Ok(b"the table".to_vec())
    };
    build_database(&network(), &Options { typical: &table, ..options(&out, false) }, &|_| {}).unwrap();
    let written = ["champions.json", "kits.json", "gear.json", "tested.json"].map(|file| std::fs::read(out.join(file)).unwrap());
    assert_eq!(given.into_inner(), written);
    assert_eq!(std::fs::read(out.join("typical.json")).unwrap(), b"the table");
}

#[test]
fn without_a_table_nothing_is_written() {
    let out = folder("table-failed");
    let table = |_: &Sources| Err(Error::Data("no table".into()));
    let built = build_database(&network(), &Options { typical: &table, ..options(&out, false) }, &|_| {});
    assert!(built.is_err());
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
}

#[test]
fn even_a_world_of_one_champion_gets_its_table() {
    let out = folder("table-made");
    build_database(&network(), &options(&out, false), &|_| {}).unwrap();
    let [champions, kits, gear, tested] =
        ["champions.json", "kits.json", "gear.json", "tested.json"].map(|file| std::fs::read(out.join(file)).unwrap());
    let files = Sources { champions: &champions, kits: &kits, gear: &gear, tested: &tested };
    let table = make(&files, 1, &|_| {}).unwrap();
    assert_eq!(table, make(&files, 2, &|_| {}).unwrap(), "the same on any number of threads");
    let table: Typical = serde_json::from_slice(&table).unwrap();
    assert!(table.builds.contains_key("Ahri"));
    // The app keeps to the same rule, and reads it from here.
    assert_eq!(table.tested, serde_json::from_slice(&tested).unwrap());
}
