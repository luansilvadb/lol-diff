//! Whatever stops an installation, and wherever, the base in use stays as it was.

mod common;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::Ordering;

use common::{folder, holds, names, sample, tree, write, write_base, FakeSite, Files};
use gamedata_client::{Bases, Error};

fn next() -> Files {
    let mut files = sample();
    files.push(("img/a.png", b"a"));
    files.push(("img/b.png", b"b"));
    files.push(("img/c.png", b"c"));
    files
}

/// index, manifest and three new files.
const REQUESTS: usize = 5;

#[test]
fn a_network_failure_at_any_request_keeps_the_previous_base() {
    let dir = folder("interrupt-network");
    write_base(&dir.join("bundled"), 1, &sample());
    let before = tree(&dir.join("bundled"));
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    for request in 1..=REQUESTS {
        let site = FakeSite::with(2, "16.25.1", &next());
        site.fail_from.store(request, Ordering::SeqCst);
        let round = bases.update(&site);
        assert!(matches!(round.error, Some(Error::Download { .. })), "request {request}");
        assert_eq!(round.index.is_some(), request > 1);
        assert_eq!(names(&dir.join("root")), Vec::<String>::new(), "request {request}");
        assert_eq!(bases.active().unwrap().release(), 1);
    }
    assert_eq!(tree(&dir.join("bundled")), before);
}

#[test]
fn a_process_that_dies_half_way_keeps_the_previous_base() {
    let dir = folder("interrupt-death");
    let root = dir.join("root");
    write_base(&root.join("2"), 2, &sample());
    let before = tree(&root.join("2"));
    let bases = Bases::new(&root, dir.join("none"));
    let site = FakeSite::with(3, "16.25.1", &next());
    site.die_at.store(REQUESTS, Ordering::SeqCst);
    assert!(catch_unwind(AssertUnwindSafe(|| bases.update(&site))).is_err());
    let leftover = format!("3.partial-{}", std::process::id());
    assert_eq!(names(&root), ["2", leftover.as_str()]);
    assert!(!root.join(&leftover).join("manifest.json").exists());
    assert_eq!(bases.active().unwrap().release(), 2);
    assert_eq!(tree(&root.join("2")), before);
    bases.clean().unwrap();
    assert_eq!(names(&root), ["2"]);
}

#[test]
fn a_complete_folder_that_was_never_renamed_is_not_a_base() {
    let dir = folder("interrupt-before-rename");
    let root = dir.join("root");
    write_base(&dir.join("bundled"), 1, &sample());
    write_base(&root.join("2.partial-123"), 2, &next());
    let bases = Bases::new(&root, dir.join("bundled"));
    assert_eq!(bases.active().unwrap().release(), 1);
    let site = FakeSite::with(2, "16.25.1", &next());
    let base = bases.update(&site).installed.unwrap();
    assert!(holds(&base.dir, &next()));
    bases.clean().unwrap();
    assert_eq!(names(&root), ["2"]);
}

#[test]
fn an_unusable_folder_with_the_name_of_the_release_is_moved_aside() {
    let dir = folder("interrupt-junk");
    let root = dir.join("root");
    write(&root.join("2").join("champions.json"), b"half");
    let bases = Bases::new(&root, dir.join("none"));
    let base = bases.update(&FakeSite::with(2, "16.25.1", &sample())).installed.unwrap();
    assert_eq!(base.dir, root.join("2"));
    assert!(holds(&base.dir, &sample()));
    assert_eq!(names(&root).len(), 2);
    bases.clean().unwrap();
    assert_eq!(names(&root), ["2"]);
}

#[test]
fn an_update_does_not_touch_the_base_on_screen() {
    let dir = folder("interrupt-on-screen");
    let root = dir.join("root");
    write_base(&root.join("2"), 2, &sample());
    let before = tree(&root.join("2"));
    let bases = Bases::new(&root, dir.join("none"));
    let base = bases.update(&FakeSite::with(3, "16.25.1", &next())).installed.unwrap();
    assert_eq!(base.release(), 3);
    assert_eq!(tree(&root.join("2")), before);
    assert_eq!(names(&root), ["2", "3"]);
}
