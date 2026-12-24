//! A source that fails stops the build, naming the URL; recorded answers read back.

mod common;

use gamedata_builder::database::{build_database, Options};
use gamedata_builder::model::items_url;
use gamedata_builder::source::{DirSource, Recording, Source, FORK};
use gamedata_builder::Error;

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

#[test]
fn a_source_missing_from_the_recorded_folder_is_a_clear_error() {
    let recorded = folder("incomplete");
    let recording = Recording::new(Box::new(network()), &recorded);
    build_database(&recording, &Options { out: &folder("incomplete-first"), icons: false }, &|_| {}).unwrap();
    std::fs::remove_file(recorded.join("raw.communitydragon.org/15.9/game/items.cdtb.bin.json")).unwrap();
    let error = error_of(&DirSource::new(&recorded), &folder("incomplete-out"));
    let url = items_url("15.9.1").unwrap();
    assert!(error.starts_with(&format!("could not get {url}: ")) && error.contains("items.cdtb.bin.json: "), "{error}");
}

#[test]
fn recorded_answers_build_the_same_database() {
    let recorded = folder("recorded");
    let (first, second) = (folder("recording-out"), folder("replayed-out"));
    let recording = Recording::new(Box::new(network()), &recorded);
    build_database(&recording, &Options { out: &first, icons: false }, &|_| {}).unwrap();
    build_database(&DirSource::new(&recorded), &Options { out: &second, icons: false }, &|_| {}).unwrap();
    assert!(recorded.join("ddragon.leagueoflegends.com/api/versions.json").is_file());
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
    assert_eq!(gamedata_builder::paths::safe_join(&base, "img/item/1.png").unwrap(), base.join("img").join("item").join("1.png"));
}
