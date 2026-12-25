//! What the sweep over a candidate says of the builds of the published database.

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

    // Every position against each enemy and once in a fight, then every role against each enemy.
    assert_eq!(report.total, slim.pairs() * (ENEMIES + 1) + 5 * ENEMIES);
    assert_eq!(report.failures, []);
    assert_eq!((report.compared, report.same_percent, report.changed), (0, None, vec![]));
}

#[test]
fn the_same_database_changes_no_main_build() {
    let slim = Slim::new();

    let report = compare(&slim, &slim);

    assert_eq!((report.compared, report.same_percent), (slim.pairs(), Some(100.0)));
    assert_eq!(report.changed, Vec::<String>::new());
}

#[test]
fn a_position_the_published_database_had_and_this_one_lacks_counts_its_builds_as_changed() {
    let wide = Slim::new().positions("Garen", &["TOP", "MIDDLE"]);
    for roles in [&["TOP"][..], &[]] {
        let report = compare(&Slim::new().positions("Garen", roles), &wide);

        assert_eq!(report.compared, wide.pairs());
        assert_eq!(report.changed, ["Garen"]);
        assert!(report.same_percent.unwrap() < 100.0, "{:?}", report.same_percent);
    }
}

#[test]
fn a_champion_that_is_gone_counts_too_and_a_new_champion_or_position_does_not() {
    let narrow = Slim::new().positions("Garen", &["TOP"]);
    let without = Slim::new().without_champion("Garen");

    let gone = compare(&without, &narrow);
    assert_eq!((gone.compared, gone.changed), (narrow.pairs(), vec!["Garen".to_string()]));

    let new_champion = compare(&narrow, &without);
    assert_eq!((new_champion.compared, new_champion.same_percent), (without.pairs(), Some(100.0)));

    let new_position = compare(&Slim::new().positions("Garen", &["TOP", "MIDDLE"]), &narrow);
    assert_eq!((new_position.compared, new_position.same_percent), (narrow.pairs(), Some(100.0)));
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

#[test]
fn another_build_about_as_good_is_no_change_and_one_worth_much_less_is() {
    let slim = Slim::new();
    let tied = Slim::new().buying("Jinx", &["Infinity Edge", "Berserker's Greaves", "Phantom Dancer", "Kraken Slayer", "Bloodthirster"]);
    let useless = Slim::new().buying("Jinx", &["Warmog's Armor", "Berserker's Greaves", "Thornmail", "Randuin's Omen"]);

    assert_eq!(compare(&slim, &tied).changed, Vec::<String>::new());
    assert_eq!(compare(&slim, &useless).changed, ["Jinx"]);
}
