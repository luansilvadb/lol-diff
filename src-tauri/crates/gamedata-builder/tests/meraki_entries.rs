//! A few Meraki entries in another shape are left out with a warning; a file that cannot be read,
//! or has more than a few of them, stops the build. Champions come from the fork, items from
//! Meraki.

mod common;

use std::sync::Mutex;

use gamedata_builder::database::{build_database, Options, Report};
use gamedata_builder::model::{champion_listing_url, source_urls, versions_url};
use gamedata_builder::source::{Source, FORK, MERAKI};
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

fn champions_url() -> String {
    format!("{FORK}/champions.json")
}

fn items_url() -> String {
    format!("{MERAKI}/items.json")
}

#[test]
fn a_bad_champion_entry_reads_as_a_champion_meraki_does_not_list() {
    let mut without = network();
    without.0.insert(champions_url(), "{}".into());
    let (_, expected) = build(&without, "lenient-without");
    let expected = std::fs::read_to_string(expected.join("champions.json")).unwrap();
    let no_roles = json!({ "resource": "MANA", "attackType": "MELEE", "positions": [] });
    for (index, bad) in [listed(json!(null)), no_roles, json!(null)].into_iter().enumerate() {
        let mut source = network();
        let entries = among(json!({ "Ahri": bad }), listed(json!("MANA")), 19);
        source.0.insert(champions_url(), entries.to_string());
        let (report, out) = build(&source, &format!("lenient-{index}"));
        let mut warnings = report.unwrap().warnings;
        warnings.retain(|warning| warning.contains("champions.json"));
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with("Meraki fork champions.json: entry \"Ahri\" left out: "), "{warnings:?}");
        assert_eq!(std::fs::read_to_string(out.join("champions.json")).unwrap(), expected);
    }
}

#[test]
fn the_good_entries_beside_a_bad_one_are_still_used() {
    let mut source = network();
    let entries = among(json!({ "Zed": null, "Ahri": listed(json!("ENERGY")) }), listed(json!("MANA")), 18);
    source.0.insert(champions_url(), entries.to_string());
    let items = among(json!({ "1001": { "passives": "x" }, "1002": null }), json!({}), 38);
    source.0.insert(items_url(), items.to_string());
    let (report, out) = build(&source, "lenient-beside");
    let mut warnings = report.unwrap().warnings;
    warnings.retain(|warning| warning.starts_with("Meraki "));
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    let champions = std::fs::read_to_string(out.join("champions.json")).unwrap();
    assert!(champions.contains(r#""resource":"ENERGY""#), "{champions}");
}

#[test]
fn a_file_that_cannot_be_read_as_a_whole_is_still_an_error() {
    for (url, text) in [(champions_url(), "[]"), (items_url(), "<html>"), (items_url(), r#"{"data":3}"#)] {
        let mut source = network();
        source.0.insert(url.clone(), text.into());
        let error = build(&source, "lenient-whole").0.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(error.starts_with(&format!("unexpected data in {url}:")), "{url}: {error}");
    }
}

#[test]
fn more_than_a_few_unreadable_entries_are_an_error_of_the_file() {
    for (url, good) in [(champions_url(), listed(json!("MANA"))), (items_url(), json!({}))] {
        let all = json!({ "First": null, "Second": null, "Third": null });
        let two_in_twenty = among(json!({ "First": null, "Second": null }), good, 18);
        for (entries, count) in [(all, "3 of 3 entries"), (two_in_twenty, "2 of 20 entries")] {
            let mut source = network();
            source.0.insert(url.clone(), entries.to_string());
            let error = build(&source, "lenient-many").0.err().map(|e| e.to_string()).unwrap_or_default();
            assert!(error.starts_with(&format!("unexpected data in {url}: {count}")), "{url}: {error}");
            assert!(error.contains("such as \"First\": invalid type: null"), "{url}: {error}");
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
    let mut listed = source_urls("15.9.1").unwrap();
    // The champion files, which their folder's listing stands for.
    listed.extend([versions_url(), champion_listing_url("15.9.1").unwrap(), champion_file_url("15.9", "103")]);
    read.sort();
    listed.sort();
    assert_eq!(read, listed);
}
