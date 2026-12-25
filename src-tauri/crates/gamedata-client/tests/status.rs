//! Each situation of the "outdated" mark.

mod common;

use std::sync::LazyLock;
use std::time::{Duration, SystemTime};

use common::{folder, sample, write_base};
use gamedata_client::{status, Base, Bases, Held, Index, Outdated, Seen, Status};

const DAY: u64 = 24 * 60 * 60;
/// 2026-12-20T00:00:00Z, when the index of these tests says it was checked.
const CHECKED: u64 = 1_797_724_800;

fn active() -> Base {
    // Once: the tests run at the same time and share it.
    static ACTIVE: LazyLock<Base> = LazyLock::new(|| {
        let dir = folder("status");
        write_base(&dir.join("bundled"), 5, &sample());
        Bases::new(dir.join("root"), dir.join("bundled")).active().unwrap()
    });
    ACTIVE.clone()
}

/// An index read `after` seconds after its `checkedAt`.
fn seen(release: u32, held: bool, after: u64) -> Seen {
    let held = held.then(|| Held { patch: "16.9.1".into(), since: "2026-12-20T00:00:00Z".into(), reasons: Vec::new() });
    let index = Index {
        format: gamedata::SCHEMA,
        release,
        patch: "16.8.1".into(),
        published_at: "2026-12-20T00:00:00.000Z".into(),
        checked_at: "2026-12-20T00:00:00.000Z".into(),
        held,
    };
    Seen { index, at: SystemTime::UNIX_EPOCH + Duration::from_secs(CHECKED + after) }
}

fn mark(seen: Option<&Seen>, failure: Option<&str>) -> Option<Outdated> {
    status(Some(&active()), Some(&active()), seen, failure).outdated
}

/// The mark with a base of `release` (patch 16.<release>.1) on disk that is not the one shown.
fn on_disk(release: u32, seen: Option<&Seen>, failure: Option<&str>) -> Option<Outdated> {
    let dir = folder(&format!("status-{release}"));
    write_base(&dir.join("bundled"), release, &sample());
    let newest = Bases::new(dir.join("root"), dir.join("bundled")).active();
    status(Some(&active()), newest.as_ref(), seen, failure).outdated
}

#[test]
fn being_offline_without_knowing_of_anything_newer_shows_no_mark() {
    assert_eq!(mark(None, None), None);
    assert_eq!(mark(None, Some("no network")), None);
    assert_eq!(mark(Some(&seen(5, false, 60)), Some("no network")), None);
    assert_eq!(mark(Some(&seen(4, false, 60)), Some("no network")), None);
    // Newer, but nothing failed yet: it is being installed.
    assert_eq!(mark(Some(&seen(6, false, 60)), None), None);
}

#[test]
fn a_newer_release_that_could_not_be_installed_says_so() {
    let expected = Outdated::Download { patch: "16.8.1".into(), error: "disk full".into() };
    assert_eq!(mark(Some(&seen(6, false, 60)), Some("disk full")), Some(expected.clone()));
    // It comes before the other reasons.
    assert_eq!(mark(Some(&seen(6, true, 9 * DAY)), Some("disk full")), Some(expected));
}

#[test]
fn a_newer_base_on_disk_that_is_not_shown_counts_as_known() {
    let download = |patch: &str| Some(Outdated::Download { patch: patch.into(), error: "e".into() });
    assert_eq!(on_disk(7, None, Some("e")), download("16.7.1"));
    // The newest of the two is named: the index's 16.8.1 is of release 6 or 9.
    assert_eq!(on_disk(7, Some(&seen(6, false, 0)), Some("e")), download("16.7.1"));
    assert_eq!(on_disk(7, Some(&seen(9, false, 0)), Some("e")), download("16.8.1"));
    assert_eq!(on_disk(4, None, Some("e")), None);
    // Nothing failed yet: it is about to be mended.
    assert_eq!(on_disk(7, None, None), None);
}

#[test]
fn held_data_and_a_stopped_robot_are_told_apart() {
    let held = Outdated::Held { patch: "16.9.1".into() };
    assert_eq!(mark(Some(&seen(5, true, 60)), None), Some(held.clone()));
    assert_eq!(mark(Some(&seen(5, true, 9 * DAY)), None), Some(held));
    assert_eq!(mark(Some(&seen(5, false, 3 * DAY)), None), None);
    assert_eq!(mark(Some(&seen(5, false, 3 * DAY + 1)), None), Some(Outdated::Stale));
    // What counts is the age the index had when read, not how long the PC has been offline since.
    assert_eq!(mark(Some(&seen(5, false, DAY)), Some("no network")), None);
}

#[test]
fn it_is_serialized_with_stable_codes_in_camel_case() {
    let json = |status: Status| serde_json::to_string(&status).unwrap();
    let base = active();
    let at = |seen: Seen, failure| json(status(Some(&base), Some(&base), Some(&seen), failure));
    assert_eq!(json(status(Some(&base), Some(&base), None, None)), r#"{"patch":"16.5.1","release":5,"outdated":null}"#);
    let download = r#"{"patch":"16.5.1","release":5,"outdated":{"code":"download","patch":"16.8.1","error":"e"}}"#;
    assert_eq!(at(seen(6, false, 0), Some("e")), download);
    let held = r#"{"patch":"16.5.1","release":5,"outdated":{"code":"held","patch":"16.9.1"}}"#;
    assert_eq!(at(seen(5, true, 0), None), held);
    let stale = r#"{"patch":"16.5.1","release":5,"outdated":{"code":"stale"}}"#;
    assert_eq!(at(seen(5, false, 4 * DAY), None), stale);
    assert_eq!(json(status(None, None, None, None)), r#"{"patch":null,"release":null,"outdated":null}"#);
}
