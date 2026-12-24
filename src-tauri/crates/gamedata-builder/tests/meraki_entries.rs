//! A few Meraki entries in another shape are left out with a warning; a file that cannot be read,
//! or has more than a few of them, stops the build.

mod common;

use std::sync::Mutex;

use gamedata_builder::database::{build_database, Options, Report};
use gamedata_builder::model::{source_urls, versions_url};
use gamedata_builder::source::{Source, MERAKI};
use serde_json::{json, Value};

use common::*;

fn build(source: &dyn Source, name: &str) -> (gamedata_builder::Result<Report>, std::path::PathBuf) {
    let out = folder(name);
    (build_database(source, &Options { out: &out, icons: false }, &|_| {}), out)
}

fn listed(resource: Value) -> Value {
    json!({ "resource": resource, "roles": ["BURST"], "attackType": "MELEE", "positions": ["TOP"] })
}

// `count` entries that read, for champions and items Data Dragon does not have: a real file has
// hundreds, and the tolerance is a share of them.
fn among(mut entries: Value, good: Value, count: usize) -> Value {
    for n in 0..count {
        entries[format!("Other{n}")] = good.clone();
    }
    entries
}

fn rate() -> Value {
    json!({ "MIDDLE": { "playRate": 1 } })
}

#[test]
fn a_bad_champion_entry_reads_as_a_champion_meraki_does_not_list() {
    let mut without = network();
    without.0.insert(format!("{MERAKI}/champions.json"), "{}".into());
    let (_, expected) = build(&without, "lenient-without");
    let expected = std::fs::read_to_string(expected.join("champions.json")).unwrap();
    let no_roles = json!({ "resource": "MANA", "attackType": "MELEE", "positions": [] });
    for (index, bad) in [listed(json!(null)), no_roles, json!(null)].into_iter().enumerate() {
        let mut source = network();
        let entries = among(json!({ "Ahri": bad }), listed(json!("MANA")), 19);
        source.0.insert(format!("{MERAKI}/champions.json"), entries.to_string());
        let (report, out) = build(&source, &format!("lenient-{index}"));
        let warnings = report.unwrap().warnings;
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with("Meraki champions.json: entry \"Ahri\" left out: "), "{warnings:?}");
        assert_eq!(std::fs::read_to_string(out.join("champions.json")).unwrap(), expected);
    }
}

#[test]
fn the_good_entries_beside_a_bad_one_are_still_used() {
    let mut source = network();
    let entries = among(json!({ "Zed": null, "Ahri": listed(json!("ENERGY")) }), listed(json!("MANA")), 18);
    source.0.insert(format!("{MERAKI}/champions.json"), entries.to_string());
    let items = among(json!({ "1001": { "passives": "x" }, "1002": null }), json!({}), 38);
    source.0.insert(format!("{MERAKI}/items.json"), items.to_string());
    let rates = json!({ "data": among(json!({ "103": null }), rate(), 19) });
    source.0.insert(format!("{MERAKI}/championrates.json"), rates.to_string());
    let (report, out) = build(&source, "lenient-beside");
    assert_eq!(report.unwrap().warnings.len(), 4);
    let champions = std::fs::read_to_string(out.join("champions.json")).unwrap();
    assert!(champions.contains(r#""resource":"ENERGY""#) && champions.contains(r#""positionRates":null"#), "{champions}");
}

#[test]
fn the_order_of_the_rates_in_an_entry_is_kept() {
    let mut source = network();
    let rates = r#"{"data":{"103":{"UTILITY":{"playRate":1},"MIDDLE":{"playRate":9},"BOTTOM":{"playRate":1}}}}"#;
    source.0.insert(format!("{MERAKI}/championrates.json"), rates.into());
    let (report, out) = build(&source, "lenient-order");
    assert!(report.unwrap().warnings.is_empty());
    let champions = std::fs::read_to_string(out.join("champions.json")).unwrap();
    assert!(champions.contains(r#""positionRates":{"SUPPORT":1,"MIDDLE":9,"BOTTOM":1}"#), "{champions}");
}

#[test]
fn a_file_that_cannot_be_read_as_a_whole_is_still_an_error() {
    for (file, text) in [("champions.json", "[]"), ("items.json", "<html>"), ("championrates.json", r#"{"data":3}"#)] {
        let mut source = network();
        source.0.insert(format!("{MERAKI}/{file}"), text.into());
        let error = build(&source, "lenient-whole").0.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(error.starts_with(&format!("unexpected data in {MERAKI}/{file}:")), "{file}: {error}");
    }
}

#[test]
fn more_than_a_few_unreadable_entries_are_an_error_of_the_file() {
    let wrapped = |file: &str, entries: Value| match file {
        "championrates.json" => json!({ "data": entries }),
        _ => entries,
    };
    let files = [("champions.json", listed(json!("MANA"))), ("championrates.json", rate()), ("items.json", json!({}))];
    for (file, good) in files {
        let all = json!({ "First": null, "Second": null, "Third": null });
        let two_in_twenty = among(json!({ "First": null, "Second": null }), good, 18);
        for (entries, count) in [(all, "3 of 3 entries"), (two_in_twenty, "2 of 20 entries")] {
            let mut source = network();
            source.0.insert(format!("{MERAKI}/{file}"), wrapped(file, entries).to_string());
            let error = build(&source, "lenient-many").0.err().map(|e| e.to_string()).unwrap_or_default();
            assert!(error.starts_with(&format!("unexpected data in {MERAKI}/{file}: {count}")), "{file}: {error}");
            assert!(error.contains("such as \"First\": invalid type: null"), "{file}: {error}");
        }
    }
}

struct Logged(FakeSource, Mutex<Vec<String>>);

impl Source for Logged {
    fn get(&self, url: &str) -> gamedata_builder::Result<Vec<u8>> {
        self.1.lock().unwrap().push(url.to_string());
        self.0.get(url)
    }
}

#[test]
fn the_listed_source_urls_are_the_ones_a_build_reads() {
    let source = Logged(network(), Mutex::new(Vec::new()));
    build(&source, "urls").0.unwrap();
    let mut read = source.1.into_inner().unwrap();
    let mut listed = source_urls("15.9.1");
    listed.push(versions_url());
    read.sort();
    listed.sort();
    assert_eq!(read, listed);
}
