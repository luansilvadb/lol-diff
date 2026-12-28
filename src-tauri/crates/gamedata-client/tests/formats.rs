//! The app after a change of format, on a PC that holds bases of the format before: they are not
//! read, the base of the installer stands in, and the releases of the new format take their place.

mod common;

use std::sync::atomic::Ordering;

use common::{changed, folder, holds, manifest, names, sample, write, write_base, FakeSite, Files};
use gamedata::cdn::Manifest;
use gamedata::SCHEMA;
use gamedata_client::{Bases, Keeper, Origin, Situation};
use std::path::Path;

/// A base as an app of the format before installed it.
fn write_former(dir: &Path, release: u32) {
    write_base(dir, release, &sample());
    let former = Manifest { format: SCHEMA - 1, ..manifest(release, "16.1.1", &sample()) };
    write(&dir.join("manifest.json"), &serde_json::to_vec(&former).unwrap());
}

fn shown(keeper: &Keeper) -> Option<(u32, Origin)> {
    keeper.shown().map(|base| (base.release(), base.origin))
}

#[test]
fn former_bases_are_dropped_at_the_start_and_the_bundled_one_is_updated() {
    let dir = folder("formats-former");
    write_base(&dir.join("bundled"), 1, &sample());
    write_former(&dir.join("root/1"), 1);
    // The releases of a format are numbered apart: an old one may well be higher.
    write_former(&dir.join("root/40"), 40);
    let site = FakeSite::default();
    site.fail_from.store(1, Ordering::SeqCst);
    let mut keeper = Keeper::open(Bases::new(dir.join("root"), dir.join("bundled")));
    assert_eq!(shown(&keeper), Some((1, Origin::Bundled)));
    assert!(names(&dir.join("root")).is_empty());
    keeper.mend(&site);
    keeper.look(&site);
    assert_eq!(shown(&keeper), Some((1, Origin::Bundled)));

    // With the site there, the update from the app before says nothing on screen.
    site.fail_from.store(0, Ordering::SeqCst);
    site.publish(1, "16.1.1", &sample());
    keeper.look(&site);
    assert_eq!((shown(&keeper), keeper.situation()), (Some((1, Origin::Bundled)), Situation::default()));
    assert!(keeper.unmended().is_none());

    let next: Files = changed(&sample(), "champions.json", br#"[{"id":"Zed"}]"#);
    site.publish(2, "16.2.1", &next);
    keeper.look(&site);
    assert_eq!(shown(&keeper), Some((2, Origin::Installed)));
    assert!(holds(&dir.join("root/2"), &next));
}

/// What was published as format 7 and is on players' PCs: higher release, and without the files the
/// new rules are in.
#[test]
fn a_new_local_base_wins_over_the_published_one_of_format_7() {
    let dir = folder("formats-seven");
    let files: Files = vec![("meta.json", br#"{"schema":7}"#), ("champions.json", b"[]"), ("draft.json", b"{}")];
    let published = Manifest { format: 7, ..manifest(1, "16.24.1", &files) };
    write_base(&dir.join("bundled"), 0, &sample());
    for local_first in [false, true] {
        write_base(&dir.join("root/1"), 1, &files);
        write(&dir.join("root/1/manifest.json"), &serde_json::to_vec(&published).unwrap());
        let bases = Bases::new(dir.join("root"), dir.join("bundled")).local_first(local_first);
        assert_eq!(bases.active().map(|base| (base.release(), base.origin)), Some((0, Origin::Bundled)));
        // Nor is it downloaded, were it still served to this app.
        let site = FakeSite::with(1, "16.24.1", &files);
        site.publish_manifest(&published);
        let mut keeper = Keeper::open(bases);
        keeper.look(&site);
        assert_eq!(shown(&keeper), Some((0, Origin::Bundled)));
    }
}

#[test]
fn a_release_takes_the_folder_a_former_base_has_under_the_same_number() {
    let dir = folder("formats-same-number");
    write_former(&dir.join("root/1"), 1);
    let bases = Bases::new(dir.join("root"), dir.join("none"));
    assert!(bases.active().is_none());
    let installed = bases.install(&FakeSite::with(1, "16.2.1", &sample()), 1, None).unwrap();
    assert_eq!((installed.release(), installed.origin), (1, Origin::Installed));
    assert!(holds(&dir.join("root/1"), &sample()));
}
