//! Installing: the first time, only what changed, and what is refused about the release itself.

mod common;

use std::sync::atomic::Ordering;

use common::{changed, entry, folder, holds, manifest, names, sample, tree, write_base, FakeSite, Files};
use gamedata::cdn::{file_path, index_path, manifest_path, Manifest};
use gamedata::{COUNTED_FILES, TYPICAL_FILE};
use gamedata_client::limits::PARALLEL;
use gamedata_client::{Bases, Error, Origin};

#[test]
fn the_first_installation_writes_every_file_and_the_manifest() {
    let dir = folder("install-first");
    let site = FakeSite::with(1, "16.24.1", &sample());
    let bases = Bases::new(dir.join("root"), dir.join("no-bundled"));
    assert!(bases.active().is_none());
    let round = bases.update(&site);
    assert!(round.succeeded(), "{:?}", round.error);
    let base = round.installed.unwrap();
    assert_eq!((base.dir.clone(), base.origin), (dir.join("root").join("1"), Origin::Installed));
    assert!(holds(&base.dir, &sample()));
    let written: Manifest = serde_json::from_slice(&std::fs::read(base.dir.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(written, manifest(1, "16.24.1", &sample()));
    assert_eq!(bases.active().unwrap().release(), 1);
    assert_eq!(names(&dir.join("root")), ["1"]);
}

#[test]
fn only_what_the_active_base_lacks_is_downloaded() {
    let dir = folder("install-delta");
    write_base(&dir.join("bundled"), 1, &sample());
    let before = tree(&dir.join("bundled"));
    // One file changes and one only moves: its content is already here.
    let mut next: Files = changed(&sample(), "champions.json", br#"[{"id":"Zed"}]"#);
    next[4].0 = "img/item/2001.png";
    let site = FakeSite::with(2, "16.25.1", &next);
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    let base = bases.update(&site).installed.unwrap();
    let champions = entry("champions.json", br#"[{"id":"Zed"}]"#);
    assert_eq!(site.asked(), [index_path(), manifest_path(2), file_path(&champions)]);
    assert!(holds(&base.dir, &next));
    assert_eq!(tree(&dir.join("bundled")), before);
}

#[test]
fn a_damaged_copy_in_the_active_base_is_downloaded_not_carried_over() {
    let dir = folder("install-bad-copy");
    write_base(&dir.join("bundled"), 1, &sample());
    std::fs::write(dir.join("bundled/img/item/1001.png"), b"PICTURE OF BOOTS").unwrap();
    let site = FakeSite::with(2, "16.25.1", &sample());
    let base = Bases::new(dir.join("root"), dir.join("bundled")).update(&site).installed.unwrap();
    assert_eq!(site.asked()[2..], [file_path(&entry("img/item/1001.png", b"picture of boots"))]);
    assert!(holds(&base.dir, &sample()));
}

#[test]
fn a_release_that_is_not_newer_is_only_noted() {
    let dir = folder("install-not-newer");
    write_base(&dir.join("bundled"), 3, &sample());
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    for release in [3, 2] {
        let site = FakeSite::with(release, "16.24.1", &sample());
        let round = bases.update(&site);
        assert!(round.succeeded() && round.installed.is_none());
        assert_eq!(round.index.unwrap().release, release);
        assert_eq!(site.asked(), [index_path()]);
    }
    assert!(!dir.join("root").exists());
}

#[test]
fn nothing_is_installed_over_a_local_base_that_would_stay_on_screen() {
    let dir = folder("install-local");
    write_base(&dir.join("bundled"), 0, &sample());
    let site = FakeSite::with(2, "16.25.1", &sample());
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    let round = bases.clone().local_first(true).update(&site);
    assert!(round.succeeded() && round.installed.is_none());
    assert_eq!(site.asked(), [index_path()]);
    assert_eq!(bases.update(&site).installed.unwrap().release(), 2);
}

#[test]
fn files_are_fetched_a_few_at_a_time() {
    let dir = folder("install-parallel");
    let paths: Vec<String> = (0..40).map(|n| format!("img/{n}.png")).chain(COUNTED_FILES.map(String::from)).collect();
    let files: Files = paths.iter().map(|path| (&*path.clone().leak(), &*path.clone().into_bytes().leak())).collect();
    let site = FakeSite::with(1, "16.24.1", &files);
    site.slow_ms.store(10, Ordering::SeqCst);
    assert!(Bases::new(dir.join("root"), dir.join("none")).update(&site).succeeded());
    let most = site.most_at_once.load(Ordering::SeqCst);
    assert!((2..=PARALLEL).contains(&most), "{most}");
}

#[test]
fn an_index_of_another_format_and_a_manifest_of_another_release_are_refused() {
    let dir = folder("install-other");
    let bases = Bases::new(dir.join("root"), dir.join("none"));
    let site = FakeSite::default();
    site.publish_manifest(&Manifest { format: gamedata::SCHEMA + 1, ..manifest(2, "16.25.1", &sample()) });
    let round = bases.update(&site);
    assert!(round.index.is_none());
    assert!(matches!(round.error, Some(Error::Contract(_))));
    site.publish(2, "16.25.1", &sample());
    site.put(&manifest_path(2), &serde_json::to_vec(&manifest(9, "16.25.1", &sample())).unwrap());
    assert!(matches!(bases.update(&site).error, Some(Error::Refused(_))));
    assert!(!dir.join("root").exists());
}

#[test]
fn the_table_of_usual_builds_comes_with_the_base_and_alone_when_nothing_else_changed() {
    let dir = folder("install-table");
    let with = |table: &'static [u8]| [sample(), vec![(TYPICAL_FILE, table)]].concat();
    let site = FakeSite::with(1, "16.24.1", &with(b"{\"builds\":{}}"));
    let bases = Bases::new(dir.join("root"), dir.join("no-bundled"));
    assert!(holds(&bases.update(&site).installed.unwrap().dir, &with(b"{\"builds\":{}}")));
    site.asked();
    // A new planner, over the same champions and items.
    let next = with(b"{\"builds\":{\"Zed\":{}}}");
    site.publish(2, "16.24.1", &next);
    let base = bases.update(&site).installed.unwrap();
    assert_eq!(site.asked()[2..], [file_path(&entry(TYPICAL_FILE, next.last().unwrap().1))]);
    assert!(holds(&base.dir, &next));
}
