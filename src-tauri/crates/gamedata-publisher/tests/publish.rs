//! The ordinary runs: the first publication, nothing new, a new patch, the same database again.

mod common;

use gamedata_publisher::report::Outcome;

use common::*;

#[test]
fn the_first_publication_has_every_file_under_its_hash() {
    let robot = Robot::new("first");
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.records), (Outcome::Published, Some(1), Some((10, 40))));
    let index = robot.index();
    assert_eq!((index.format, index.release, index.patch.as_str(), index.held), (6, 1, "15.1.1", None));
    assert_eq!(index.published_at, index.checked_at);
    let manifest = robot.manifest(1);
    manifest.check().unwrap();
    for path in ["champions.json", "items.json", "runes.json", "summoners.json", "meta.json", "texts/en.json", "texts/pt-BR.json", "img/champion/C00.png"] {
        assert!(manifest.files.iter().any(|file| file.path == path), "{path}");
    }
    for file in &manifest.files {
        let bytes = std::fs::read(robot.site().blob(file)).unwrap();
        assert_eq!((gamedata_publisher::files::sha256(&bytes), bytes.len() as u64), (file.sha256.clone(), file.size));
    }
    // 10 champions × 6, 40 items, 2 rune icons, 7 shards and 1 spell.
    let icons = report.icons.unwrap();
    assert_eq!((icons.total, icons.downloaded, icons.reused), (110, 110, 0));
}

#[test]
fn a_run_with_unchanged_sources_neither_builds_nor_downloads() {
    let robot = Robot::new("unchanged");
    robot.check();
    let before = std::fs::read(robot.folder.join("site/robot/v6/state.json")).unwrap();
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.outcome.exit_code(), report.release), (Outcome::Unchanged, 0, Some(1)));
    // The version and, standing for the champion files, the listing of their folder: it has no
    // validator, so its content is compared.
    let versions = "https://ddragon.leagueoflegends.com/api/versions.json".to_string();
    assert_eq!(robot.network.gets.lock().unwrap().as_slice(), [versions, listing_url("15.1")]);
    assert_eq!(*robot.engine.calls.lock().unwrap(), 1);
    assert_eq!(std::fs::read(robot.folder.join("site/robot/v6/state.json")).unwrap(), before);
}

#[test]
fn an_idle_robot_says_it_is_alive_once_a_day() {
    let robot = Robot::new("pulse");
    robot.check();
    let first = robot.index();
    robot.later(23);
    robot.check();
    assert_eq!(robot.index(), first);
    robot.later(1);
    robot.check();
    let second = robot.index();
    assert!(second.checked_at > first.checked_at);
    assert_eq!((second.release, second.published_at), (1, first.published_at));
    robot.later(1);
    robot.check();
    assert_eq!(robot.index().checked_at, second.checked_at);
}

#[test]
fn a_new_patch_adds_only_the_files_that_changed() {
    let mut robot = Robot::new("patch");
    robot.check();
    robot.edit(|world| {
        world.version = "15.2.1".into();
        world.price(1001, 350);
    });
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.patch.as_deref()), (Outcome::Published, Some(2), Some("15.2.1")));
    assert_eq!(report.numbers.len(), 1, "{:?}", report.numbers);
    // Every icon has a new URL in a new patch, and the same content.
    assert_eq!(report.icons.unwrap().downloaded, 110);
    let old: Vec<String> = robot.manifest(1).files.into_iter().map(|file| file.sha256).collect();
    let new: Vec<String> =
        robot.manifest(2).files.into_iter().filter(|file| !old.contains(&file.sha256)).map(|file| file.path).collect();
    assert_eq!(new, ["items.json", "meta.json"]);
    // The URLs of the old patch are forgotten, or their list would grow with every patch.
    let cache = std::fs::read_to_string(robot.folder.join("site/robot/v6/icons.json")).unwrap();
    assert!(cache.contains("15.2.1") && !cache.contains("15.1.1"));
}

#[test]
fn changed_sources_that_build_the_same_database_publish_nothing() {
    let mut robot = Robot::new("same");
    robot.check();
    robot.edit(|world| world.revision += 1);
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release), (Outcome::Unchanged, Some(1)));
    let icons = report.icons.unwrap();
    assert_eq!((icons.downloaded, icons.reused, robot.icons_fetched()), (0, 110, 0));
    // The new state of the sources is remembered.
    robot.later(1);
    assert_eq!((robot.check(), *robot.engine.calls.lock().unwrap()), (Outcome::Unchanged, 1));
}

#[test]
fn a_new_builder_or_a_source_without_validators_builds_again() {
    let mut robot = Robot::new("builder");
    robot.check();
    robot.ids.builder = "builder-2".into();
    assert_eq!(robot.try_check().unwrap().icons.unwrap().reused, 110);
    *robot.network.no_validators.lock().unwrap() = true;
    for _ in 0..2 {
        assert!(robot.try_check().unwrap().records.is_some(), "built");
    }
}
