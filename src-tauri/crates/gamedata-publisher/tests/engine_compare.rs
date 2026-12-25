//! What the sweep over a candidate counts as changed against the published database.

mod common;

use common::Slim;
use gamedata_publisher::engine::{check_engine, EngineReport};

// Each build is asked against no enemy and four of them.
const ENEMIES: u32 = 5;

fn compare(candidate: &Slim, published: &Slim) -> EngineReport {
    check_engine(&candidate.db(), Some(&published.db()))
}

#[test]
fn every_build_and_counter_list_of_a_sound_database_is_computed_without_failure() {
    let slim = Slim::new();

    let report = check_engine(&slim.db(), None);

    // Every position against each enemy, then every role the same way.
    assert_eq!(report.total, slim.pairs() * ENEMIES + 5 * ENEMIES);
    assert_eq!(report.failures, []);
    assert_eq!((report.compared, report.same_percent, report.changed), (0, None, vec![]));
}

#[test]
fn the_same_database_changes_no_main_build() {
    let slim = Slim::new();

    let report = compare(&slim, &slim);

    assert_eq!((report.compared, report.same_percent), (slim.pairs() * ENEMIES, Some(100.0)));
    assert_eq!(report.changed, Vec::<String>::new());
}

#[test]
fn a_position_the_published_database_had_and_this_one_lacks_counts_its_builds_as_changed() {
    let wide = Slim::new().positions("Garen", &["TOP", "MIDDLE"]);
    for roles in [&["TOP"][..], &[]] {
        let report = compare(&Slim::new().positions("Garen", roles), &wide);

        assert_eq!(report.compared, wide.pairs() * ENEMIES);
        assert_eq!(report.changed, ["Garen"]);
        assert!(report.same_percent.unwrap() < 100.0, "{:?}", report.same_percent);
    }
}

#[test]
fn a_champion_that_is_gone_counts_too_and_a_new_champion_or_position_does_not() {
    let narrow = Slim::new().positions("Garen", &["TOP"]);
    let without = Slim::new().without_champion("Garen");

    let gone = compare(&without, &narrow);
    assert_eq!((gone.compared, gone.changed), (narrow.pairs() * ENEMIES, vec!["Garen".to_string()]));

    let new_champion = compare(&narrow, &without);
    assert_eq!((new_champion.compared, new_champion.same_percent), (without.pairs() * ENEMIES, Some(100.0)));

    let new_position = compare(&Slim::new().positions("Garen", &["TOP", "MIDDLE"]), &narrow);
    assert_eq!((new_position.compared, new_position.same_percent), (narrow.pairs() * ENEMIES, Some(100.0)));
}

#[test]
fn a_champion_whose_core_item_is_gone_is_listed_as_changed() {
    let mut jinx = Slim::new();
    jinx.champions.retain(|champion| champion["id"] == "Jinx");
    assert_eq!(check_engine(&jinx.db(), None).failures, []);
    let without = Slim::new().without_items(&["Infinity Edge", "Kraken Slayer", "Yun Tal Wildarrows"]);

    let report = compare(&without, &Slim::new());

    assert!(report.changed.contains(&"Jinx".to_string()), "{:?}", report.changed);
    assert!(report.same_percent.unwrap() < 100.0);
}
