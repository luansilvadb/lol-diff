//! A base built on this PC: the manifest it is given, and that a published release replaces it.

mod common;

use std::fs;

use common::{entry, folder, sample, write, FakeSite};
use gamedata_client::{damaged, seal, Bases, Depth, Error};

const META: &[u8] = br#"{"schema":6,"version":"16.9.1","builtAt":"2026-12-24T10:00:00.000Z","champions":1,"items":1}"#;

#[test]
fn a_local_base_is_release_zero_in_the_shape_of_the_robot() {
    let dir = folder("seal");
    let bundled = dir.join("database");
    write(&bundled.join("meta.json"), META);
    write(&bundled.join("img/item/1001.png"), b"boots");
    write(&bundled.join("champions.json"), b"[]");
    // Of an earlier run: the new one does not list itself.
    write(&bundled.join("manifest.json"), b"old");

    let manifest = seal(&bundled).unwrap();

    let files = [("champions.json", &b"[]"[..]), ("img/item/1001.png", b"boots"), ("meta.json", META)];
    assert_eq!(manifest.files, files.map(|(path, content)| entry(path, content)));
    let text = fs::read_to_string(bundled.join("manifest.json")).unwrap();
    let start = r#"{"format":6,"release":0,"patch":"16.9.1","publishedAt":"2026-12-24T10:00:00.000Z","files":[{"path":"champions.json","sha256":""#;
    assert!(text.starts_with(start) && text.ends_with("}]}\n"), "{text}");

    let bases = Bases::new(dir.join("root"), &bundled);
    let base = bases.active().unwrap();
    assert_eq!((base.release(), damaged(&base, Depth::Full).len()), (0, 0));
    assert_eq!(bases.update(&FakeSite::with(1, "16.1.1", &sample())).installed.unwrap().release(), 1);
}

#[test]
fn a_folder_without_meta_is_not_sealed() {
    let dir = folder("seal-nothing");
    assert!(matches!(seal(&dir), Err(Error::File { .. })));
    assert!(!dir.join("manifest.json").exists());
}
