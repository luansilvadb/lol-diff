//! A source that fails stops the build, naming the URL; the files of the patch are asked for as
//! they are now; recorded answers read back.

mod common;

use std::sync::Mutex;

use gamedata_builder::database::{build_database, Options};
use gamedata_builder::source::{DirSource, Recording, Source, FORK};
use gamedata_builder::{Error, Result};

use common::*;

fn error_of(source: &dyn Source, out: &std::path::Path) -> String {
    let built = build_database(source, &Options { out, icons: false }, &|_| {});
    built.err().map(|e| e.to_string()).unwrap_or_default()
}

#[test]
fn a_failing_source_file_stops_the_build_and_says_the_url() {
    for url in network().0.keys() {
        let mut source = network();
        source.0.remove(url);
        let out = folder("failing");
        assert_eq!(error_of(&source, &out), format!("could not get {url}: offline"));
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "nothing is written without {url}");
    }
}

#[test]
fn a_source_file_that_is_not_what_it_should_be_stops_the_build() {
    let url = format!("{FORK}/champions.json");
    let mut source = network();
    source.0.insert(url.clone(), "<html>".into());
    let error = error_of(&source, &folder("shape"));
    assert!(error.starts_with(&format!("unexpected data in {url}:")), "{error}");
}

struct Logged(FakeSource, Mutex<Vec<String>>);

impl Source for Logged {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        self.1.lock().unwrap().push(url.to_string());
        self.0.get(url)
    }
}

// Every address a build asks for, with the icons.
fn asked(source: FakeSource, name: &str) -> Vec<String> {
    let logged = Logged(source, Mutex::new(Vec::new()));
    build_database(&logged, &Options { out: &folder(name), icons: true }, &|_| {}).unwrap();
    logged.1.into_inner().unwrap()
}

fn stamps(asked: &[String]) -> Vec<&str> {
    let patch = format!("{HOST}/15.9/");
    let mut stamps: Vec<&str> = asked
        .iter()
        .filter(|url| url.starts_with(&patch))
        .map(|url| url.split_once("?v=").expect("a file of the patch with no stamp").1)
        .collect();
    stamps.sort_unstable();
    stamps.dedup();
    stamps
}

#[test]
fn the_files_of_the_patch_are_asked_with_the_stamp_of_its_folders() {
    let first = asked(network(), "stamped");
    // Only the files of the patch: `latest`, the lists and the fork are not cached for a year.
    let plain: Vec<&String> = first.iter().filter(|url| !url.contains("?v=")).collect();
    assert_eq!(plain.len(), 1 + watched("15.9").len() + 1 + 1, "{plain:?}");
    let [stamp] = stamps(&first)[..] else { panic!("one stamp for every file") };
    // A file written again shows in the list of its folder, and the stamp follows.
    let mut corrected = network();
    let champions = listing_url("15.9");
    let later = corrected.0[&champions].replace("03:52:48", "09:00:00");
    corrected.0.insert(champions, later);
    assert_ne!(stamps(&asked(corrected, "stamped-again")), [stamp]);
}

#[test]
fn a_source_missing_from_the_recorded_folder_is_a_clear_error() {
    let recorded = folder("incomplete");
    let recording = Recording::new(Box::new(network()), &recorded);
    build_database(&recording, &Options { out: &folder("incomplete-first"), icons: false }, &|_| {}).unwrap();
    std::fs::remove_file(recorded.join("raw.communitydragon.org/15.9/game/items.cdtb.bin.json")).unwrap();
    let error = error_of(&DirSource::new(&recorded), &folder("incomplete-out"));
    let url = records_url("15.9");
    assert!(error.starts_with(&format!("could not get {url}: ")) && error.contains("items.cdtb.bin.json: "), "{error}");
}

#[test]
fn recorded_answers_build_the_same_database() {
    let recorded = folder("recorded");
    let (first, second) = (folder("recording-out"), folder("replayed-out"));
    let recording = Recording::new(Box::new(network()), &recorded);
    build_database(&recording, &Options { out: &first, icons: false }, &|_| {}).unwrap();
    build_database(&DirSource::new(&recorded), &Options { out: &second, icons: false }, &|_| {}).unwrap();
    assert!(recorded.join("raw.communitydragon.org/latest/content-metadata.json").is_file());
    // The listing of a folder is kept as a file inside it, beside the champions'.
    let champions = "raw.communitydragon.org/15.9/plugins/rcp-be-lol-game-data/global/default/v1/champions";
    assert!(recorded.join(champions).join("103.json").is_file());
    assert!(recorded.join(champions.replace("org/15.9", "org/json/15.9")).join("index.json").is_file());
    for file in ["champions.json", "items.json", "texts/pt-BR.json"] {
        assert_eq!(std::fs::read(first.join(file)).unwrap(), std::fs::read(second.join(file)).unwrap());
    }
}

#[test]
fn a_path_from_the_sources_cannot_leave_its_folder() {
    let base = folder("paths");
    for bad in ["../x", "a/../../x", "a//b", "C:/x", "a\\..\\b", ""] {
        assert!(matches!(gamedata_builder::paths::safe_join(&base, bad), Err(Error::Path(_))), "{bad}");
    }
    assert_eq!(
        gamedata_builder::paths::safe_join(&base, "img/item/1.png").unwrap(),
        base.join("img").join("item").join("1.png")
    );
}
