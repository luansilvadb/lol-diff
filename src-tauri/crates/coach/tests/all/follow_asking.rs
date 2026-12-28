//! Until when matches are asked about, what a lesser rune is worth and held against, what a report
//! leaves out, and that what was fought once says the same again.

use advisor::Lane;
use coach::follow::{
    brings, lesser_row, merged, pages_of, sides, worth_asking, Agreement, Brought, Decision, Duels,
    Kind, Report, Spot, Told, Whole,
};
use serde_json::json;

use crate::common::decided::{decisions, told, World, OTHER};
use crate::common::world;

/// `count` questions of one lane: the engine goes for 1, most people for `usual`, and those of the
/// first `other` took 2 where the rest took 1.
fn asked(count: usize, usual: u32, other: usize) -> Vec<Told> {
    let one = |n| Told {
        spot: Spot::new("Ahri", Lane::Middle, 7, Default::default()),
        best: 1,
        usual,
        pick: if n < other { 2 } else { 1 },
        ..Told::default()
    };
    (0..count).map(one).collect()
}

#[test]
fn matches_are_asked_about_while_any_of_the_four_questions_can_be_answered() {
    let open = |of: &Brought| worth_asking(sides(of), 150, 6000);
    // Nobody against the engine, and one rune in each row: nothing to tell apart.
    let none = Brought {
        keystones: asked(150, 1, 0),
        pages: asked(150, 1, 0),
        spells: asked(150, 1, 0),
        lesser: asked(150, 1, 0),
    };
    assert!(!open(&none));
    // The keystone never parts; any of the other three still keeps it going.
    let parted = asked(150, 2, 40);
    let pages = Brought {
        pages: parted.clone(),
        ..none.clone()
    };
    let spells = Brought {
        spells: parted,
        ..none.clone()
    };
    let lesser = Brought {
        lesser: asked(150, 1, 40),
        ..none
    };
    assert!(open(&pages) && open(&spells) && open(&lesser));
}

#[test]
fn a_lesser_rune_is_only_held_against_those_taken_with_its_keystone() {
    let Some(world) = world() else { return };
    let tree = world.sheets.runes().next().expect("there are runes").tree;
    let row = |row: u8| -> Vec<u32> {
        let all = world.sheets.runes();
        let there = all.filter(|one| one.tree == tree && one.row == row);
        there.map(|one| one.id).collect()
    };
    let (keystones, minor) = (row(0), row(1));
    let of = |keystone: u32, rune: u32| lesser_row(&world.sheets, &[keystone, rune], rune);
    assert_ne!(of(keystones[0], minor[0]), of(keystones[1], minor[0]));
    assert_eq!(of(keystones[0], minor[0]), of(keystones[0], minor[1]));
    // In the place of the second tree it is held against those of the second tree.
    let second = [keystones[0], 0, 0, 0, minor[0]];
    let second = lesser_row(&world.sheets, &second, minor[0]);
    assert_ne!(second, of(keystones[0], minor[0]));
}

#[test]
fn a_lesser_rune_gains_over_its_page_and_what_was_fought_once_says_the_same() {
    let Some(world) = world() else { return };
    let known = (&world.sheets, &world.typical);
    let place = ("Ahri".to_string(), Lane::Middle, Vec::new());
    let pages = pages_of(known, &[place], 2).remove(0);
    let flat = World {
        worth: 0.0,
        lead: 0.0,
        greedy: 0.0,
    };
    let mut one: Decision = decisions(flat, 1, 1).remove(0);
    for (n, someone) in one.people.iter_mut().enumerate() {
        someone.champion = world.champions[n * 7].id.clone();
    }
    one.people[one.me].champion = "Ahri".to_string();
    one.spells = vec![4, 14];
    one.runes = vec![0; 6];
    let ask = |one: &Decision, duels: &Duels| {
        let said = brings(known, &[(one, &pages)], duels, 2).remove(0);
        said.expect("Ahri has a sheet")
    };
    // The runes of the page the engine goes for: nothing to gain over it.
    one.runes = ask(&one, &Duels::default()).page.runes;
    let duels = Duels::default();
    let first = ask(&one, &duels);
    assert_eq!(first.lesser.len(), 5, "{:?}", first.lesser);
    assert!(
        first.lesser.iter().all(|(_, gain)| *gain == 0.0),
        "{:?}",
        first.lesser
    );
    let again = ask(&one, &duels);
    assert_eq!((&again, &ask(&one, &Duels::default())), (&first, &first));
}

fn report(count: usize) -> serde_json::Value {
    let world = World {
        worth: 25.0,
        lead: 5.0,
        greedy: 0.0,
    };
    let items = told(&decisions(world, count, 1), |_, _| OTHER, 2.0);
    let when = ("2026-01-31".to_string(), "16.24".to_string());
    let plain = |_: u32| vec![Kind::Plain];
    let report = Report::new(
        when,
        (&items, &items),
        &Brought::default(),
        (&plain, &plain),
    );
    serde_json::to_value(report).expect("a report is JSON")
}

#[test]
fn a_total_that_was_not_measured_is_left_out() {
    let few = report(40);
    assert!(few.get("total").is_none(), "{:?}", few.get("total"));
    assert!(report(6000)["total"]["wins"].is_number());
}

#[test]
fn the_whole_search_only_speaks_of_the_same_patch_and_engine() {
    let found = Agreement {
        decisions: 200,
        items: 160,
        ..Agreement::default()
    };
    let whole = Whole {
        patch: "16.24".to_string(),
        engine: "a1".to_string(),
        found,
    };
    let text = serde_json::to_string(&whole).expect("it is JSON");
    let read: Whole = serde_json::from_str(&text).expect("what was just written");
    assert_eq!(read.of("16.24", "a1"), Some(found));
    assert_eq!(
        (read.of("16.24", "b2"), read.of("17.1", "a1")),
        (None, None)
    );
    // The file of before says nothing of either.
    let bare = serde_json::to_string(&found).expect("it is JSON");
    assert!(serde_json::from_str::<Whole>(&bare).is_err());
    // Nor does it enter a report that another engine answered.
    let before = json!({ "engine": "a1", "champions": {}, "agreement": { "pages": 1 } });
    let after = |engine| json!({ "engine": engine, "champions": {}, "agreement": { "pages": 31 } });
    let of = |engine| merged(before.clone(), after(engine)).expect("both have champions");
    assert_eq!(of("a1")["agreement"]["pages"], 31);
    assert_eq!(of("b2")["agreement"]["pages"], 1);
}
