//! A few entries in another shape are left out with a warning; a file that cannot be read, or has more than a few of them, stops the build.

mod common;

use gamedata_builder::database::{build_database, Report};
use gamedata_builder::source::Source;
use serde_json::json;

use common::*;

fn build(source: &dyn Source, name: &str) -> (gamedata_builder::Result<Report>, std::path::PathBuf) {
    let out = folder(name);
    (build_database(source, &options(&out, false), &|_| {}), out)
}

#[test]
fn a_file_that_cannot_be_read_as_a_whole_is_still_an_error() {
    let strings = strings_url("15.9", "pt_br");
    let cases = [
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
