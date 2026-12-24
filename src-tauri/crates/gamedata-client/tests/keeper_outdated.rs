//! The "outdated" mark while the newest base on this PC is damaged and cannot be mended.

mod common;

use std::path::Path;
use std::sync::atomic::Ordering;

use common::{folder, sample, write, write_base, FakeSite};
use gamedata_client::{Bases, Keeper, Outdated};

fn keeper(dir: &Path) -> Keeper {
    Keeper::open(Bases::new(dir.join("root"), dir.join("bundled")))
}

fn shown(keeper: &Keeper) -> Option<(u32, u32)> {
    keeper.shown().map(|base| (base.release(), keeper.revision()))
}

fn down(site: &FakeSite, down: bool) {
    site.fail_from.store(usize::from(down), Ordering::SeqCst);
}

#[test]
fn a_damaged_newest_base_marks_the_older_one_outdated_with_no_network_until_it_is_mended() {
    let dir = folder("keeper-unusable");
    write_base(&dir.join("bundled"), 1, &sample());
    write_base(&dir.join("root").join("2"), 2, &sample());
    write(&dir.join("root").join("2").join("champions.json"), b"broken");
    let site = FakeSite::with(2, "16.2.1", &sample());
    down(&site, true);
    let mut keeper = keeper(&dir);
    // Nothing failed yet: it is about to be mended.
    assert_eq!(keeper.situation().status.outdated, None);

    keeper.mend(&site);
    let marked = |keeper: &Keeper| matches!(keeper.situation().status.outdated, Some(Outdated::Download { patch, .. }) if patch == "16.2.1");
    assert!(marked(&keeper));
    keeper.look(&site);
    assert!(marked(&keeper));
    assert_eq!(shown(&keeper), Some((1, 1)));

    down(&site, false);
    keeper.mend(&site);
    assert_eq!(shown(&keeper), Some((2, 2)));
    assert_eq!(keeper.situation().status.outdated, None);
}

#[test]
fn a_damaged_older_base_with_no_network_shows_no_mark() {
    let dir = folder("keeper-older-damaged");
    write_base(&dir.join("bundled"), 2, &sample());
    write_base(&dir.join("root").join("1"), 1, &sample());
    write(&dir.join("root").join("1").join("champions.json"), b"broken");
    let site = FakeSite::with(2, "16.2.1", &sample());
    down(&site, true);
    let mut keeper = keeper(&dir);
    keeper.mend(&site);
    keeper.look(&site);
    assert_eq!(shown(&keeper), Some((2, 1)));
    assert_eq!(keeper.situation().status.outdated, None);
}
