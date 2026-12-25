//! The combat sheets written beside the records: from the same files, each fetched once, and a
//! champion that cannot be read is said and left out.

mod common;

use std::collections::HashMap;
use std::sync::Mutex;

use gamedata_builder::database::{build_database, Options, Report};
use gamedata_builder::source::Source;
use gamedata_builder::Result;
use serde_json::Value;

use common::*;

fn build(source: &dyn Source, name: &str) -> (Report, Value, Value) {
    let out = folder(name);
    let report = build_database(source, &Options { out: &out, icons: false }, &|_| {}).unwrap();
    let read = |file: &str| serde_json::from_slice(&std::fs::read(out.join(file)).unwrap()).unwrap();
    (report, read("kits.json"), read("gear.json"))
}

#[test]
fn every_champion_and_item_gets_its_sheet_under_the_patch_of_the_database() {
    let (report, kits, gear) = build(&network(), "sheets");
    assert_eq!(kits["ahri"]["champion"], "ahri");
    assert_eq!(kits.as_object().unwrap().len(), report.meta.champions);
    assert_eq!(gear["patch"], "15.9");
    assert_eq!(gear["items"][0]["id"], 1001);
    assert!(!report.warnings.iter().any(|line| line.contains("sheet")), "{:?}", report.warnings);
}

#[test]
fn a_champion_that_cannot_be_read_is_left_out_and_said() {
    let mut source = network();
    let url = record_url("15.9", "ahri");
    let record = source.0[&url].replace("mCharacterPassiveSpell", "mGone");
    source.0.insert(url, record);
    let (report, kits, _) = build(&source, "sheets-lost");
    assert_eq!(kits.as_object().unwrap().len(), 0);
    assert!(report.warnings.iter().any(|line| line.starts_with("champion Ahri: no combat sheet: ")), "{:?}", report.warnings);
}

struct Counted(FakeSource, Mutex<HashMap<String, usize>>);

impl Source for Counted {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let address = url.split_once('?').map_or(url, |(address, _)| address);
        *self.1.lock().unwrap().entry(address.to_string()).or_default() += 1;
        self.0.get(url)
    }
}

#[test]
fn no_file_is_fetched_twice_for_the_sheets() {
    let source = Counted(network(), Mutex::new(HashMap::new()));
    build(&source, "sheets-once");
    let asked = source.1.into_inner().unwrap();
    for url in [record_url("15.9", "ahri"), records_url("15.9"), perks_url("15.9"), shared_url("15.9"), strings_url("15.9", "en_us")] {
        assert_eq!(asked.get(&url), Some(&1), "{url}");
    }
    assert!(asked.iter().all(|(url, times)| !url.ends_with(".json") || *times == 1), "{asked:?}");
}
