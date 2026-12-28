//! The folder the installer takes: replaced only when complete.

mod common;

use std::fs;
use std::sync::atomic::Ordering;

use common::{entry, folder, holds, names, sample, tree, write, write_base, FakeSite};
use gamedata::cdn::{file_path, index_path, manifest_path};
use gamedata_client::{prepare, swap, Bases, Error};

#[test]
fn downloads_the_whole_release_with_its_manifest() {
    let dir = folder("prepare-new");
    let site = FakeSite::with(3, "16.25.1", &sample());
    let manifest = prepare(&site, &dir.join("database")).unwrap();
    assert_eq!(manifest.release, 3);
    assert!(holds(&dir.join("database"), &sample()));
    assert_eq!(Bases::new(dir.join("root"), dir.join("database")).active().unwrap().release(), 3);
    assert_eq!(names(&dir), ["database"]);
}

#[test]
fn files_already_there_are_reused_even_without_a_manifest() {
    let dir = folder("prepare-reuse");
    let out = dir.join("database");
    // As `npm run fetch-data` leaves it: meta.json and no manifest.
    write(&out.join("meta.json"), br#"{"version":"16.1.1"}"#);
    write(&out.join("img/champion/Annie.png"), b"picture of Annie");
    write(&out.join("champions.json"), b"[]");
    write(&out.join("old.json"), b"{}");
    let site = FakeSite::with(3, "16.25.1", &sample());
    prepare(&site, &out).unwrap();
    assert_eq!(site.asked().len(), 2 + 5);
    assert!(holds(&out, &sample()));
    assert_eq!(names(&dir), ["database"]);
    // Again, with everything there: only the index and the manifest.
    prepare(&site, &out).unwrap();
    assert_eq!(site.asked(), [index_path(), manifest_path(3)]);
}

#[test]
fn a_failed_download_keeps_the_old_folder() {
    let dir = folder("prepare-fails");
    let out = dir.join("database");
    write_base(&out, 1, &sample());
    let before = tree(&out);
    let site = FakeSite::with(2, "16.25.1", &[sample(), vec![("new.json", b"{}" as &[u8])]].concat());
    site.put(&file_path(&entry("new.json", b"{}")), b"[]");
    assert!(matches!(prepare(&site, &out), Err(Error::Mismatch(_))));
    site.fail_from.store(1, Ordering::SeqCst);
    assert!(prepare(&site, &out).is_err());
    assert_eq!(tree(&out), before);
    assert_eq!(names(&dir), ["database"]);
}

#[test]
fn a_folder_that_is_not_a_database_is_never_replaced() {
    let dir = folder("prepare-foreign");
    write(&dir.join("documents/thesis.txt"), b"years of work");
    let site = FakeSite::with(2, "16.25.1", &sample());
    assert!(matches!(prepare(&site, &dir.join("documents")), Err(Error::Refused(_))));
    assert_eq!(tree(&dir), [("documents/thesis.txt".to_string(), b"years of work".to_vec())]);
    assert!(site.asked().is_empty());
    // An empty one is fine.
    fs::create_dir(dir.join("empty")).unwrap();
    prepare(&site, &dir.join("empty")).unwrap();
}

#[test]
fn a_run_killed_between_the_two_renames_is_recovered() {
    let dir = folder("prepare-killed");
    write_base(&dir.join("database.gamedata-old"), 1, &sample());
    let site = FakeSite::default();
    // Offline: the old folder is back under its name all the same.
    site.fail_from.store(1, Ordering::SeqCst);
    assert!(prepare(&site, &dir.join("database")).is_err());
    assert_eq!(names(&dir), ["database"]);
    assert!(holds(&dir.join("database"), &sample()));
}

#[test]
fn when_the_new_folder_cannot_take_the_place_the_old_one_comes_back() {
    let dir = folder("prepare-swap");
    let (new, out, old) = (dir.join("new"), dir.join("out"), dir.join("old"));
    write(&new.join("a"), b"new");
    write(&out.join("a"), b"old");
    let failing = |from: &std::path::Path, to: &std::path::Path| {
        if from == new {
            return Err(Error::Refused("the rename fails".into()));
        }
        fs::rename(from, to).map_err(|error| Error::Refused(error.to_string()))
    };
    assert!(swap(&new, &out, &old, failing).is_err());
    assert_eq!(fs::read(out.join("a")).unwrap(), b"old");
    assert_eq!(names(&dir), ["new", "out"]);
}
