//! Finding damaged files and fetching them again.

mod common;

use std::fs;
use std::path::Path;

use common::{entry, folder, holds, names, sample, tree, write_base, FakeSite};
use gamedata::cdn::file_path;
use gamedata_client::{damaged, Base, Bases, Depth, Origin};

/// A missing file, a JSON changed keeping its size and an image changed keeping its size.
fn damage(dir: &Path) {
    fs::remove_file(dir.join("img/champion/Annie.png")).unwrap();
    fs::write(dir.join("champions.json"), br#"[{"id":"Anna#"}]"#.get(..16).unwrap()).unwrap();
    fs::write(dir.join("img/item/1001.png"), b"picture of BOOTS").unwrap();
}

fn paths(base: &Base, depth: Depth) -> Vec<String> {
    damaged(base, depth).into_iter().map(|file| file.path).collect()
}

fn fetched(site: &FakeSite) -> Vec<String> {
    let mut asked = site.asked();
    asked.sort();
    asked
}

fn requests_for(files: &[&str]) -> Vec<String> {
    let content = |name: &str| sample().into_iter().find(|(path, _)| *path == name).unwrap().1;
    let mut wanted: Vec<String> = files.iter().map(|name| file_path(&entry(name, content(name)))).collect();
    wanted.sort();
    wanted
}

#[test]
fn quick_hashes_only_json_and_full_hashes_everything() {
    let dir = folder("repair-check");
    write_base(&dir.join("bundled"), 1, &sample());
    let base = Bases::new(dir.join("root"), dir.join("bundled")).active().unwrap();
    assert!(damaged(&base, Depth::Full).is_empty());
    damage(&base.dir);
    fs::write(base.dir.join("meta.json"), b"{}").unwrap();
    assert_eq!(paths(&base, Depth::Quick), ["meta.json", "champions.json", "img/champion/Annie.png"]);
    let full = ["meta.json", "champions.json", "img/champion/Annie.png", "img/item/1001.png"];
    assert_eq!(paths(&base, Depth::Full), full);
}

#[test]
fn only_the_damaged_files_of_an_installed_base_are_downloaded() {
    let dir = folder("repair-installed");
    write_base(&dir.join("root/1"), 1, &sample());
    let bases = Bases::new(dir.join("root"), dir.join("none"));
    let base = bases.active().unwrap();
    damage(&base.dir);
    let site = FakeSite::with(1, "16.1.1", &sample());
    let repaired = bases.repair(&site, &base, &damaged(&base, Depth::Full)).unwrap();
    assert_eq!(repaired.dir, base.dir);
    assert_eq!(fetched(&site), requests_for(&["champions.json", "img/champion/Annie.png", "img/item/1001.png"]));
    assert!(holds(&base.dir, &sample()));
    // Nothing damaged: nothing fetched.
    bases.repair(&site, &base, &[]).unwrap();
    assert!(site.asked().is_empty());
}

#[test]
fn a_repair_that_fails_leaves_the_file_as_it_was() {
    let dir = folder("repair-fails");
    write_base(&dir.join("root/1"), 1, &sample());
    let bases = Bases::new(dir.join("root"), dir.join("none"));
    let base = bases.active().unwrap();
    fs::write(base.dir.join("img/item/1001.png"), b"picture of BOOTS").unwrap();
    let before = tree(&base.dir);
    let site = FakeSite::default();
    site.put(&file_path(&entry("img/item/1001.png", b"picture of boots")), b"still not boots!");
    assert!(bases.repair(&site, &base, &damaged(&base, Depth::Full)).is_err());
    assert_eq!(tree(&base.dir), before);
}

#[test]
fn a_damaged_bundled_base_is_installed_under_the_root_and_wins_over_it() {
    let dir = folder("repair-bundled");
    write_base(&dir.join("bundled"), 1, &sample());
    damage(&dir.join("bundled"));
    let before = tree(&dir.join("bundled"));
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    let base = bases.active().unwrap();
    let site = FakeSite::with(1, "16.1.1", &sample());
    let repaired = bases.repair(&site, &base, &damaged(&base, Depth::Full)).unwrap();
    assert_eq!((repaired.dir.clone(), repaired.origin), (dir.join("root").join("1"), Origin::Installed));
    assert!(repaired.replaces_bundled());
    assert_eq!(fetched(&site), requests_for(&["champions.json", "img/champion/Annie.png", "img/item/1001.png"]));
    assert!(holds(&repaired.dir, &sample()));
    assert_eq!(tree(&dir.join("bundled")), before);
    bases.clean().unwrap();
    assert_eq!(bases.active().unwrap().dir, repaired.dir);
}

#[test]
fn a_copy_already_under_the_root_is_mended_and_marked() {
    let dir = folder("repair-existing-copy");
    write_base(&dir.join("bundled"), 1, &sample());
    write_base(&dir.join("root/1"), 1, &sample());
    damage(&dir.join("bundled"));
    fs::remove_file(dir.join("root/1/texts/en.json")).unwrap();
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    let base = bases.active().unwrap();
    assert_eq!(base.origin, Origin::Bundled);
    let site = FakeSite::with(1, "16.1.1", &sample());
    bases.repair(&site, &base, &damaged(&base, Depth::Full)).unwrap();
    assert_eq!(fetched(&site), requests_for(&["texts/en.json"]));
    assert_eq!(bases.active().unwrap().dir, dir.join("root").join("1"));
}

#[test]
fn paths_the_manifest_does_not_list_are_never_written() {
    let dir = folder("repair-foreign");
    write_base(&dir.join("root/1"), 1, &sample());
    let bases = Bases::new(dir.join("root"), dir.join("none"));
    let base = bases.active().unwrap();
    let site = FakeSite::with(1, "16.1.1", &sample());
    bases.repair(&site, &base, &[entry("../../escape", b"x")]).unwrap();
    assert!(site.asked().is_empty());
    assert_eq!(names(&dir), ["root"]);
}
