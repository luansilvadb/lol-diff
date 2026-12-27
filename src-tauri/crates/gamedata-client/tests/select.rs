//! Which base is shown.

mod common;

use std::path::Path;

use common::{folder, manifest, sample, write, write_base};
use gamedata::cdn::Manifest;
use gamedata_client::{Bases, Origin};

fn chosen(dir: &Path) -> Option<(u32, Origin)> {
    let base = Bases::new(dir.join("root"), dir.join("bundled")).active()?;
    Some((base.release(), base.origin))
}

#[test]
fn the_highest_release_wins_wherever_it_is() {
    let dir = folder("select-highest");
    assert_eq!(chosen(&dir), None);
    write_base(&dir.join("bundled"), 5, &sample());
    assert_eq!(chosen(&dir), Some((5, Origin::Bundled)));
    write_base(&dir.join("root/4"), 4, &sample());
    assert_eq!(chosen(&dir), Some((5, Origin::Bundled)));
    write_base(&dir.join("root/10"), 10, &sample());
    write_base(&dir.join("root/9"), 9, &sample());
    assert_eq!(chosen(&dir), Some((10, Origin::Installed)));
}

#[test]
fn at_the_same_release_the_bundled_one_wins_unless_the_other_replaces_it() {
    let dir = folder("select-tie");
    write_base(&dir.join("bundled"), 5, &sample());
    write_base(&dir.join("root/5"), 5, &sample());
    assert_eq!(chosen(&dir), Some((5, Origin::Bundled)));
    write(&dir.join("root/5/replaces-bundled"), b"");
    assert_eq!(chosen(&dir), Some((5, Origin::Installed)));
}

#[test]
fn a_local_base_wins_only_where_it_is_asked_to_and_only_as_the_bundled_one() {
    let dir = folder("select-local");
    let first = |yes: bool| {
        let base = Bases::new(dir.join("root"), dir.join("bundled")).local_first(yes).active().unwrap();
        (base.release(), base.origin)
    };
    write_base(&dir.join("bundled"), 0, &sample());
    write_base(&dir.join("root/3"), 3, &sample());
    assert_eq!(first(false), (3, Origin::Installed));
    assert_eq!(first(true), (0, Origin::Bundled));
    // A copy of an earlier local base, left when that one was mended.
    write_base(&dir.join("root/0"), 0, &sample());
    write(&dir.join("root/0/replaces-bundled"), b"");
    assert_eq!(first(true), (0, Origin::Bundled));
    // A published one in the package is like any other.
    write_base(&dir.join("bundled"), 2, &sample());
    assert_eq!(first(true), (3, Origin::Installed));
}

#[test]
fn a_base_without_what_was_counted_from_matches_is_incomplete() {
    let dir = folder("select-incomplete");
    write_base(&dir.join("bundled"), 1, &sample());
    for lacking in ["strength.json", "tested.json"] {
        let mut files = sample();
        files.retain(|(path, _)| *path != lacking);
        write_base(&dir.join("root/2"), 2, &files);
        assert_eq!(chosen(&dir), Some((1, Origin::Bundled)), "{lacking}");
    }
    write_base(&dir.join("root/2"), 2, &sample());
    assert_eq!(chosen(&dir), Some((2, Origin::Installed)));
}

#[test]
fn folders_that_cannot_be_trusted_are_ignored() {
    let dir = folder("select-ignored");
    // An installer of an old version brings no manifest.
    write(&dir.join("bundled/champions.json"), b"[]");
    let store = |folder: &str, manifest: &Manifest| {
        write(&dir.join(folder).join("manifest.json"), &serde_json::to_vec(manifest).unwrap());
    };
    store("root/1", &Manifest { format: 5, ..manifest(1, "p", &sample()) });
    write(&dir.join("root/2/manifest.json"), b"{ not json");
    let mut hostile = manifest(3, "p", &sample());
    hostile.files[0].path = "../escape".into();
    store("root/3", &hostile);
    store("root/9", &manifest(8, "p", &sample()));
    store("root/007", &manifest(7, "p", &sample()));
    store("root/6.partial-1", &manifest(6, "p", &sample()));
    store("root/newest", &manifest(99, "p", &sample()));
    std::fs::create_dir_all(dir.join("root/4")).unwrap();
    assert_eq!(chosen(&dir), None);
}
