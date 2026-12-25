//! What piles up over the match is only told apart where it changes something.

mod common;

use advisor::{Catalog, Kind, Lane, Opening, Owned, Player, Timeline};
use common::*;
use gamedata::gear::{Condition, Gear, Growth, GrowthEvent, ItemSheet, Piece, Source};

/// The counts an item owned from the start is asked about with, minute by minute.
fn counts(catalog: &Catalog, id: u32, lane: Lane) -> Vec<f64> {
    let player = Player {
        lane,
        owned: vec![Owned { id, since: 0.0 }],
        ..Player::default()
    };
    let line = Timeline::run(catalog, &player, &[], Opening::At(0.0), 40.0);
    let held = (0..40).map(|minute| line.held_at(catalog, f64::from(minute)));
    let mut all: Vec<f64> = held
        .flat_map(|held| held.items().to_vec())
        .filter(|item| item.id == id)
        .map(|item| item.units)
        .collect();
    all.dedup();
    all
}

fn growing(growth: Growth, conditions: Vec<Condition>) -> ItemSheet {
    let source = Source {
        event: GrowthEvent::Minute,
        units: 1.0,
    };
    let mut sheet = item(1, 1000);
    sheet.growth = vec![Growth {
        max: Some(20.0),
        sources: vec![source],
        ..growth
    }];
    sheet.pieces = vec![Piece {
        conditions,
        ..Piece::default()
    }];
    sheet
}

#[test]
fn a_count_that_only_opens_something_is_asked_about_twice() {
    let sheet = growing(Growth::default(), vec![Condition::AtLeast(7.0)]);
    let catalog = catalog(vec![sheet]);
    assert_eq!(counts(&catalog, 1, Lane::Middle), [0.0, 7.0]);
}

#[test]
fn a_count_that_does_nothing_is_never_asked_about() {
    let catalog = catalog(vec![growing(Growth::default(), Vec::new())]);
    assert_eq!(counts(&catalog, 1, Lane::Middle), [0.0]);
}

/// The planner reads no formulas: over the real items, none whose count is multiplied into
/// something may be among those it takes as standing still.
#[test]
fn no_real_item_that_uses_its_count_stands_still() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/gear/gear.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("skipped: no sheets in src-tauri/target");
        return;
    };
    let gear: Gear = serde_json::from_str(&text).expect("gear.json is a Gear");
    let catalog = Catalog::new(&gear.items);
    let mut still = 0;
    for sheet in gear.items.iter().filter(|sheet| !sheet.growth.is_empty()) {
        let known = catalog.get(sheet.id).expect("every sheet is in");
        let lane = match known.kind {
            Kind::Jungle => Lane::Jungle,
            Kind::Support => Lane::Support,
            _ => Lane::Middle,
        };
        let marks = serde_json::to_string(&sheet.pieces).expect("a piece is JSON");
        let growth = &sheet.growth[0];
        let named = format!("{{\"Stacks\":\"{}\"}}", growth.name);
        let counts_for = marks.contains(&named) || !growth.per_unit.is_empty();
        let few = counts(&catalog, sheet.id, lane).len() <= 2;
        assert!(!(counts_for && few), "{} stands still", sheet.name);
        still += usize::from(few);
    }
    assert!(still > 0, "nothing stands still: the shortcut is gone");
}
