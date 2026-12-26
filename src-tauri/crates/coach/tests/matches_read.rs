//! Matches read from files, and what is seen in the bags of made-up ones.

mod common;

use std::path::{Path, PathBuf};

use advisor::Catalog;
use coach::matches::{bags, fold, games, moments, Bag, Game};
use common::{played, world, Draw, World, LANES};
use serde_json::{json, Value};

/// A folder of its own for each test, taken away at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[Vec<Value>]) -> Folder {
        let path = std::env::temp_dir().join(format!("coach-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("a folder");
        for (at, lines) in files.iter().enumerate() {
            let lines: Vec<String> = lines.iter().map(Value::to_string).collect();
            std::fs::write(path.join(format!("{at}.jsonl")), lines.join("\n")).expect("a file");
        }
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Ten lines: a match of these champions, all with `items` at 14. The first side wins.
fn game(champions: &[String], gold: u32, items: &[u32]) -> Vec<Value> {
    let one = |(at, champion): (usize, &String)| {
        json!({
            "tier": "GOLD", "champion": champion, "lane": LANES[at % 5].1, "minutes": 25.0,
            "win": at < 5, "gold": gold + at as u32, "turrets": 3,
            "at": [[14, 5000, 90, 9, [1, 1, 1], items]],
        })
    };
    champions.iter().enumerate().map(one).collect()
}

fn read(folder: &Path) -> Vec<Game> {
    games(&[folder], 2).expect("they can be read").0
}

#[test]
fn a_match_counts_once_and_what_is_not_one_does_not_count() {
    let names: Vec<String> = (0..10).map(|at| format!("Someone{at}")).collect();
    let (one, other) = (game(&names, 9000, &[]), game(&names, 9500, &[]));
    let mut nobody_won = game(&names, 9900, &[]);
    nobody_won[0]["win"] = json!(false);
    let twice = [one.clone(), nobody_won].concat();
    let folder = Folder::new("matches", &[one, twice, other]);
    let (all, told) = games(&[&folder.0], 2).expect("they can be read");
    assert_eq!(
        (all.len(), told.games, told.repeated, told.broken),
        (2, 2, 1, 1)
    );
    // The same folder twice is the same matches, in the same order.
    let (again, told) = games(&[&folder.0, &folder.0], 3).expect("they can be read");
    assert_eq!((again, told.repeated), (all, 4));
}

#[test]
fn half_a_match_is_an_error_and_not_a_match() {
    let names: Vec<String> = (0..10).map(|at| format!("Someone{at}")).collect();
    let mut lines = game(&names, 9000, &[]);
    lines.pop();
    let folder = Folder::new("half", &[lines]);
    assert!(games(&[&folder.0], 1).is_err());
}

#[test]
fn a_match_is_never_in_both_halves() {
    let halves = fold(1000, Some(301), 7);
    assert_eq!((halves.fit.len(), halves.hidden.len()), (150, 151));
    assert!(halves.fit.is_disjoint(&halves.hidden));
    assert_eq!(halves, fold(1000, Some(301), 7));
    assert_ne!(halves, fold(1000, Some(301), 8));
    let all = fold(9, Some(50), 7);
    assert_eq!(all.fit.len() + all.hidden.len(), 9);
}

/// Everybody of drawn champions with the same items.
fn seen(world: &World, name: &str, items: &[u32], turned: bool) -> Vec<Bag> {
    let mut draw = Draw::new(11);
    let pick = |at: usize| draw.from(&played(world, LANES[at % 5].1, |_| true)).clone();
    let mut champions: Vec<String> = (0..10).map(pick).collect();
    if turned {
        champions.rotate_left(5);
    }
    let folder = Folder::new(name, &[game(&champions, 9000, items)]);
    let all = read(&folder.0);
    let items: Vec<_> = world.sheets.items().cloned().collect();
    let catalog = Catalog::new(&items);
    let with = (&world.sheets, &world.typical);
    let make = |moment: &_| bags(&world.sheets, &catalog, moment).expect("nobody is refused");
    moments(with, &[(0, &all[0])], &[14.0, 20.0], 2, &make).concat()
}

#[test]
fn an_empty_bag_is_worth_nothing() {
    let Some(world) = world() else { return };
    let all = seen(world, "empty", &[], false);
    // Nobody is seen at 20, so that minute is not made up.
    assert_eq!(all.len(), 10);
    for bag in all {
        assert_eq!(bag.value, Default::default(), "{}", bag.champion);
        assert_eq!((bag.stats.price, bag.stats.finished), (0.0, 0.0));
    }
}

#[test]
fn only_raw_defense_counts_for_less_than_the_fight_says() {
    let Some(world) = world() else { return };
    let (giants_belt, long_sword) = (1011, 1036);
    for bag in seen(world, "belt", &[giants_belt], false) {
        let value = bag.value;
        // All it gives is health.
        assert!(
            value.effects().abs() < 1e-9 && value.damage.abs() < 1e-9,
            "{value:?}"
        );
        assert!((value.defense_counted() - value.counted).abs() < 1e-9);
        assert!(bag.stats.defense > 0.0 && bag.stats.damage == 0.0);
    }
    for bag in seen(world, "sword", &[long_sword], false) {
        assert_eq!(bag.value.counted, bag.value.team);
        assert!(bag.stats.damage > 0.0 && bag.stats.defense == 0.0);
    }
}

#[test]
fn a_bag_is_worth_as_much_on_either_side() {
    let Some(world) = world() else { return };
    let mut one = seen(world, "one", &[1011, 1036], false);
    let other = seen(world, "other", &[1011, 1036], true);
    one.rotate_left(5);
    for (one, other) in one.iter().zip(&other) {
        assert_eq!((&one.champion, one.won), (&other.champion, !other.won));
        // Who strikes first is told by the order of the sides, so a little is left.
        let apart = (one.value.team - other.value.team).abs();
        assert!(
            apart < 3.0,
            "{}: {:?} {:?}",
            one.champion,
            one.value,
            other.value
        );
    }
}
