//! Wrong content and hostile manifests leave nothing behind.

mod common;

use common::{changed, entry, folder, manifest, names, sample, write_base, FakeSite, Files};
use gamedata::cdn::{file_path, index_path, manifest_path, Manifest};
use gamedata_client::limits::{DATABASE_BYTES, FILE_BYTES, INDEX_BYTES, MANIFEST_BYTES};
use gamedata_client::{Bases, Error};

const NEW: &[u8] = br#"[{"id":"Zed"}]"#;

/// The error of installing release 2 over a bundled release 1 when `champions.json` arrives as `sent`.
fn served_instead(name: &str, sent: &[u8]) -> Error {
    let dir = folder(name);
    write_base(&dir.join("bundled"), 1, &sample());
    let site = FakeSite::with(2, "16.25.1", &changed(&sample(), "champions.json", NEW));
    site.put(&file_path(&entry("champions.json", NEW)), sent);
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    let round = bases.update(&site);
    assert!(round.installed.is_none());
    assert_eq!(names(&dir.join("root")), Vec::<String>::new());
    assert_eq!(bases.active().unwrap().release(), 1);
    round.error.unwrap()
}

#[test]
fn a_wrong_hash_a_wrong_size_and_a_cut_file_leave_nothing_behind() {
    assert!(matches!(served_instead("security-hash", br#"[{"id":"Zyd"}]"#), Error::Mismatch(_)));
    assert!(matches!(served_instead("security-longer", br#"[{"id":"Zedd"}]"#), Error::TooLarge { .. }));
    assert!(matches!(served_instead("security-cut", br#"[{"id":"#), Error::Mismatch(_)));
}

/// Publishes `manifest` as release 2 and checks that it is refused before anything is fetched.
fn assert_refused(dir: &std::path::Path, manifest: Manifest, what: &str) {
    let site = FakeSite::default();
    site.publish_manifest(&manifest);
    let round = Bases::new(dir.join("root"), dir.join("bundled")).update(&site);
    assert!(round.error.is_some() && round.installed.is_none(), "{what}");
    assert_eq!(site.asked(), [index_path(), manifest_path(2)], "{what}");
    assert!(!dir.join("root").exists(), "{what}");
}

fn with_paths(paths: &[&str]) -> Manifest {
    let mut manifest = manifest(2, "16.25.1", &sample());
    manifest.files.extend(paths.iter().map(|path| entry(path, b"x")));
    manifest
}

#[test]
fn hostile_paths_are_refused_before_anything_is_written() {
    let dir = folder("security-paths");
    write_base(&dir.join("bundled"), 1, &sample());
    let hostile = [
        "..", "../escape", "img/../../escape", "/etc/passwd", "\\\\host\\share", "C:/escape", "c:escape", "a\\b",
        "a:stream", "CON", "img/NUL.png", "com1.json", "COM0", "lpt¹.txt", "con .txt", "CONOUT$", "a.", "a ", "a//b",
        "manifest.json", "Manifest.JSON", "manifest.json/x", "replaces-bundled", "x.partial", "x.partial/y",
    ];
    for path in hostile {
        assert_refused(&dir, with_paths(&[path]), path);
    }
    for pair in [["a.json", "a.json"], ["img/A.png", "IMG/a.png"], ["a", "a/b"], ["b/c", "B"]] {
        assert_refused(&dir, with_paths(&pair), &pair.join(" + "));
    }
    assert_eq!(names(&dir), ["bundled"]);
}

#[test]
fn an_incomplete_release_is_refused_before_anything_is_downloaded() {
    let dir = folder("security-incomplete");
    write_base(&dir.join("bundled"), 1, &sample());
    for lacking in ["strength.json", "tested.json"] {
        let mut manifest = manifest(2, "16.25.1", &sample());
        manifest.files.retain(|file| file.path != lacking);
        assert_refused(&dir, manifest, lacking);
    }
}

#[test]
fn sizes_over_the_limits_are_refused() {
    let dir = folder("security-sizes");
    write_base(&dir.join("bundled"), 1, &sample());
    let mut huge = manifest(2, "16.25.1", &sample());
    huge.files[0].size = FILE_BYTES + 1;
    assert_refused(&dir, huge, "one file");
    let mut total = manifest(2, "16.25.1", &Files::new());
    let count = DATABASE_BYTES / FILE_BYTES + 1;
    total.files = (0..count).map(|n| entry(&format!("{n}.png"), b"x")).collect();
    total.files.iter_mut().for_each(|file| file.size = FILE_BYTES);
    assert_refused(&dir, total, "all of them");
    assert_refused(&dir, manifest(2, "16.25.1", &Files::new()), "no files at all");

    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    let site = FakeSite::with(2, "16.25.1", &sample());
    site.put(&manifest_path(2), &vec![b' '; MANIFEST_BYTES as usize + 1]);
    assert!(matches!(bases.update(&site).error, Some(Error::TooLarge { .. })));
    site.put(&index_path(), &vec![b' '; INDEX_BYTES as usize + 1]);
    assert!(matches!(bases.update(&site).error, Some(Error::TooLarge { .. })));
    assert!(!dir.join("root").exists());
}
