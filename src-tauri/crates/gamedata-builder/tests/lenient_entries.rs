//! A few entries in another shape, champions of the fork or item records of the game, are left
//! out with a warning; a file that cannot be read, or has more than a few of them, stops the build.

mod common;

use gamedata_builder::database::{build_database, Options, Report};
use gamedata_builder::source::{Source, FORK};
use serde_json::{json, Value};

use common::*;

fn build(source: &dyn Source, name: &str) -> (gamedata_builder::Result<Report>, std::path::PathBuf) {
    let out = folder(name);
    (build_database(source, &Options { out: &out, icons: false }, &|_| {}), out)
}

fn listed(resource: Value) -> Value {
    json!({ "resource": resource, "roles": ["BURST"], "attackType": "MELEE", "positions": ["TOP"] })
}

// `count` entries that read, for champions and items the game does not list: a real file has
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
    let (report, out) = build(&source, "lenient-beside");
    let mut warnings = report.unwrap().warnings;
    warnings.retain(|warning| warning.starts_with("Meraki "));
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let champions = std::fs::read_to_string(out.join("champions.json")).unwrap();
    assert!(champions.contains(r#""resource":"ENERGY""#), "{champions}");
}

#[test]
fn a_file_that_cannot_be_read_as_a_whole_is_still_an_error() {
    let strings = strings_url("15.9", "pt_br");
    let cases = [
        (champions_url(), "[]"),
        (records_url("15.9"), "<html>"),
        (records_url("15.9"), "[1]"),
        // What the game answers for a path it does not have: a web page.
        (strings.clone(), "<!DOCTYPE html><html></html>"),
        (strings, r#"{"version":5}"#),
    ];
    for (url, text) in cases {
        let mut source = network();
        source.0.insert(url.clone(), text.into());
        let error = build(&source, "lenient-whole").0.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(error.starts_with(&format!("unexpected data in {url}:")), "{url}: {error}");
    }
}

#[test]
fn more_than_a_few_unreadable_champions_are_an_error_of_the_file() {
    let url = champions_url();
    let all = json!({ "First": null, "Second": null, "Third": null });
    let two_in_twenty = among(json!({ "First": null, "Second": null }), listed(json!("MANA")), 18);
    for (entries, count) in [(all, "3 of 3 entries"), (two_in_twenty, "2 of 20 entries")] {
        let mut source = network();
        source.0.insert(url.clone(), entries.to_string());
        let error = build(&source, "lenient-many").0.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(error.starts_with(&format!("unexpected data in {url}: {count}")), "{url}: {error}");
        assert!(error.contains("such as \"First\": invalid type: null"), "{url}: {error}");
    }
}

#[test]
fn an_item_record_in_another_shape_counts_as_unreadable() {
    let mut source = network();
    let broken = json!({ "Items/1001": { "mDataValues": "none" } });
    source.0.insert(records_url("15.9"), broken.to_string());
    let error = build(&source, "lenient-record").0.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(error.starts_with(&format!("unexpected data in {}: 1 of 1 entries", records_url("15.9"))), "{error}");
}

#[test]
fn a_bad_entry_of_a_client_file_is_left_out_and_many_stop_the_build() {
    let url = client_url("15.9", "default", "perks.json");
    let good = |n: u32| json!({ "id": 9000 + n, "name": "Other", "shortDesc": "", "iconPath": "" });
    let with = |bad: usize| {
        let mut entries = perks().as_array().unwrap().clone();
        entries.extend((0..38).map(good));
        entries.extend((0..bad).map(|_| json!({ "id": 1 })));
        let mut source = network();
        source.0.insert(url.clone(), json!(entries).to_string());
        source
    };
    let (report, _) = build(&with(1), "lenient-client");
    let warnings = report.unwrap().warnings;
    assert!(warnings.iter().any(|w| w.starts_with("CommunityDragon perks.json: entry ")), "{warnings:?}");
    let error = build(&with(3), "lenient-client-many").0.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(error.starts_with(&format!("unexpected data in {url}: 3 of 43 entries")), "{error}");
}
