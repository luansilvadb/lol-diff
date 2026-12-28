//! A base built on this PC: the manifest it is given, and that a published release replaces it.

mod common;

use std::fs;

use common::{entry, folder, sample, write, FakeSite};
use gamedata::{COUNTED_FILES, FORCE_FILE, SCHEMA};
use gamedata_client::{damaged, seal, Bases, Depth, Error};

const META: &[u8] = br#"{"version":"16.9.1","builtAt":"2026-12-24T10:00:00.000Z","champions":1,"items":1}"#;

#[test]
fn a_local_base_is_release_zero_in_the_shape_of_the_robot() {
    let dir = folder("seal");
    let bundled = dir.join("database");
    write(&bundled.join("meta.json"), META);
    write(&bundled.join("img/item/1001.png"), b"boots");
    write(&bundled.join("champions.json"), b"[]");
    write(&bundled.join("strength.json"), b"{}");
    write(&bundled.join("tested.json"), b"{ }");
    // Of an earlier run: the new one does not list itself.
    write(&bundled.join("manifest.json"), b"old");

    let manifest = seal(&bundled).unwrap();

    let files = [
        ("champions.json", &b"[]"[..]), ("img/item/1001.png", b"boots"), ("meta.json", META), ("strength.json", b"{}"),
        ("tested.json", b"{ }"),
    ];
    assert_eq!(manifest.files, files.map(|(path, content)| entry(path, content)));
    let text = fs::read_to_string(bundled.join("manifest.json")).unwrap();
    let rest = r#""release":0,"patch":"16.9.1","publishedAt":"2026-12-24T10:00:00.000Z","files":[{"path":"champions.json","sha256":""#;
    let start = format!(r#"{{"format":{SCHEMA},{rest}"#);
    assert!(text.starts_with(&start) && text.ends_with("}]}\n"), "{text}");

    let bases = Bases::new(dir.join("root"), &bundled);
    let base = bases.active().unwrap();
    assert_eq!((base.release(), damaged(&base, Depth::Full).len()), (0, 0));
    assert_eq!(bases.update(&FakeSite::with(1, "16.1.1", &sample())).installed.unwrap().release(), 1);
}

/// Bases from before the list of the engine have none, and serve as well as those that do.
#[test]
fn a_base_is_whole_with_or_without_the_list_of_the_engine() {
    for with in [false, true] {
        let dir = folder(&format!("seal-force-{with}"));
        let bundled = dir.join("database");
        write(&bundled.join("meta.json"), META);
        COUNTED_FILES.iter().for_each(|name| write(&bundled.join(name), b"{}"));
        if with {
            write(&bundled.join(FORCE_FILE), b"{}");
        }
        let manifest = seal(&bundled).unwrap();
        assert_eq!(manifest.files.iter().any(|file| file.path == FORCE_FILE), with);
        let base = Bases::new(dir.join("root"), &bundled).active().unwrap();
        assert_eq!(damaged(&base, Depth::Full).len(), 0);
    }
}

#[test]
fn a_folder_without_meta_is_not_sealed() {
    let dir = folder("seal-nothing");
    assert!(matches!(seal(&dir), Err(Error::File { .. })));
    assert!(!dir.join("manifest.json").exists());
}

#[test]
fn a_folder_without_what_was_counted_from_matches_is_not_sealed() {
    let dir = folder("seal-incomplete");
    write(&dir.join("meta.json"), META);
    write(&dir.join("strength.json"), b"{}");
    assert!(matches!(seal(&dir), Err(Error::Refused(_))));
    assert!(!dir.join("manifest.json").exists());
}
