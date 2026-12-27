//! One run of the app: what is on screen and what is said about it, as the site comes and goes.

mod common;

use std::fs;
use std::path::Path;
use std::sync::atomic::Ordering;

use common::{changed, folder, names, sample, write, write_base, FakeSite};
use gamedata::cdn::{index_path, Held, Index};
use gamedata_client::{Bases, Cause, Keeper, Situation};

const NEW: &[u8] = br#"[{"id":"Zed"}]"#;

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
fn with_no_base_it_asks_again_soon_and_says_the_network_is_missing() {
    let dir = folder("keeper-empty");
    let site = FakeSite::with(1, "16.25.1", &sample());
    down(&site, true);
    let mut keeper = keeper(&dir);
    keeper.mend(&site);

    let waits: Vec<u64> = (0..6).map(|_| keeper.look(&site).as_secs()).collect();
    assert_eq!(waits, [30, 60, 120, 240, 300, 300]);
    assert_eq!(shown(&keeper), None);
    assert_eq!(keeper.situation().problem.map(|problem| problem.cause), Some(Cause::Offline));

    down(&site, false);
    assert_eq!(keeper.look(&site).as_secs(), 3600);
    assert_eq!(shown(&keeper), Some((1, 1)));
    assert_eq!(keeper.situation().problem, None);
}

#[test]
fn a_newer_release_takes_the_screen_and_one_that_cannot_be_had_is_tried_again() {
    let dir = folder("keeper-update");
    write_base(&dir.join("bundled"), 1, &sample());
    let site = FakeSite::with(1, "16.1.1", &sample());
    let mut keeper = keeper(&dir);
    keeper.look(&site);
    assert_eq!(shown(&keeper), Some((1, 1)));

    site.publish(2, "16.2.1", &changed(&sample(), "champions.json", NEW));
    keeper.look(&site);
    assert_eq!(shown(&keeper), Some((2, 2)));

    // The index arrives, the files of release 3 do not.
    site.publish(3, "16.3.1", &changed(&sample(), "champions.json", br#"[{"id":"Ahri"}]"#));
    site.asked();
    site.fail_from.store(3, Ordering::SeqCst);
    assert_eq!(keeper.look(&site).as_secs(), 300);
    assert_eq!(shown(&keeper), Some((2, 2)));
    assert_eq!(keeper.situation().problem.map(|problem| problem.cause), Some(Cause::Offline));
    assert!(!keeper.situation().fetch_failing);

    site.asked();
    assert_eq!(keeper.look(&site).as_secs(), 600);
    assert!(keeper.situation().fetch_failing);
}

#[test]
fn a_failing_fetch_is_told_from_the_first_retry_on_until_one_works() {
    let dir = folder("keeper-failing");
    write_base(&dir.join("bundled"), 1, &sample());
    let site = FakeSite::with(1, "16.1.1", &sample());
    let mut keeper = keeper(&dir);
    let told = [true, true, true, false, true].map(|off| {
        down(&site, off);
        keeper.look(&site);
        keeper.situation().fetch_failing
    });
    assert_eq!(told, [false, true, true, false, false]);
}

/// A picture is gone and the site cannot give it back: the repair fails while the look works.
fn unmendable(name: &str) -> (Keeper, FakeSite) {
    let dir = folder(name);
    write_base(&dir.join("root").join("1"), 1, &sample());
    fs::remove_file(dir.join("root").join("1").join("img/champion/Annie.png")).unwrap();
    let site = FakeSite::with(1, "16.1.1", &changed(&sample(), "img/champion/Annie.png", b"another"));
    (keeper(&dir), site)
}

#[test]
fn a_repair_that_goes_on_failing_is_tried_again_and_not_told() {
    let (mut keeper, site) = unmendable("keeper-unmended");
    let waits = [(); 2].map(|()| {
        keeper.mend(&site);
        keeper.look(&site).as_secs()
    });
    assert_eq!(waits, [300, 600]);
    assert_eq!(keeper.situation(), Situation::default());
}

#[test]
fn failed_repairs_do_not_count_as_failed_looks() {
    let (mut keeper, site) = unmendable("keeper-unmended-stumble");
    let told = [false, true, true, false].map(|off| {
        down(&site, off);
        keeper.mend(&site);
        keeper.look(&site);
        keeper.situation().fetch_failing
    });
    assert_eq!(told, [false, false, true, false]);
}

#[test]
fn a_robot_that_holds_data_back_or_stopped_long_ago_is_nothing_to_tell() {
    let dir = folder("keeper-held");
    write_base(&dir.join("bundled"), 1, &sample());
    let site = FakeSite::with(1, "16.1.1", &sample());
    let held = Held { patch: "16.2.1".into(), since: "2020-01-01T00:00:00.000Z".into(), reasons: Vec::new() };
    let index = Index { format: gamedata::SCHEMA, release: 1, patch: "16.1.1".into(), published_at: held.since.clone(), checked_at: held.since.clone(), held: Some(held) };
    site.put(&index_path(), &serde_json::to_vec(&index).unwrap());
    let mut keeper = keeper(&dir);
    assert_eq!(keeper.look(&site).as_secs(), 3600);
    assert_eq!(shown(&keeper), Some((1, 1)));
    assert_eq!(keeper.situation(), Situation::default());
    assert_eq!(serde_json::to_string(&keeper.situation()).unwrap(), r#"{"problem":null,"fetchFailing":false}"#);
}

#[test]
fn a_damaged_download_leaves_the_installers_base_on_screen_until_it_is_mended() {
    let dir = folder("keeper-damaged");
    write_base(&dir.join("bundled"), 1, &sample());
    write_base(&dir.join("root").join("2"), 2, &sample());
    write(&dir.join("root").join("2").join("champions.json"), b"broken");
    let site = FakeSite::with(2, "16.2.1", &sample());
    down(&site, true);
    let mut keeper = keeper(&dir);
    assert_eq!(shown(&keeper), Some((1, 1)));

    keeper.mend(&site);
    keeper.look(&site);
    assert_eq!(shown(&keeper), Some((1, 1)));
    assert_eq!(names(&dir.join("root")), ["2"]);

    down(&site, false);
    keeper.mend(&site);
    assert_eq!(shown(&keeper), Some((2, 2)));
}

#[test]
fn a_missing_picture_is_brought_back_under_the_same_base_and_read_again() {
    let dir = folder("keeper-picture");
    write_base(&dir.join("root").join("1"), 1, &sample());
    let picture = dir.join("root").join("1").join("img/champion/Annie.png");
    fs::remove_file(&picture).unwrap();
    let site = FakeSite::with(1, "16.1.1", &sample());
    let mut keeper = keeper(&dir);
    assert_eq!(shown(&keeper), Some((1, 1)));

    keeper.mend(&site);
    assert_eq!(shown(&keeper), Some((1, 2)));
    assert!(picture.is_file());

    // Once it worked it is not checked again in this run.
    fs::remove_file(&picture).unwrap();
    keeper.mend(&site);
    assert_eq!(shown(&keeper), Some((1, 2)));
}

#[test]
fn old_releases_go_at_the_start_only_while_the_newest_can_be_read() {
    let dir = folder("keeper-clean");
    for release in [1, 2] {
        write_base(&dir.join("root").join(release.to_string()), release, &sample());
    }
    write(&dir.join("root").join("2").join("champions.json"), b"broken");
    assert_eq!(shown(&keeper(&dir)), Some((1, 1)));
    assert_eq!(names(&dir.join("root")), ["1", "2"]);

    write_base(&dir.join("root").join("2"), 2, &sample());
    assert_eq!(shown(&keeper(&dir)), Some((2, 1)));
    assert_eq!(names(&dir.join("root")), ["2"]);
}
