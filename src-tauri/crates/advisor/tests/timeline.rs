//! Trips to base: parts first, room made by selling, boots apart, stacks and transformations.

mod common;

use advisor::economy::income::projected_gold;
use advisor::{Catalog, Lane, Opening, Owned, Player, Slots, Timeline};
use common::*;
use gamedata::gear::{Category, Effect, Growth, GrowthEvent, ItemSheet, Source};

const SWORD: u32 = 10;
const TEAR: u32 = 11;

fn growth(becomes: Option<u32>) -> Vec<Growth> {
    vec![Growth {
        name: "mana".to_string(),
        max: Some(360.0),
        seconds_to_max: Some(448.0),
        sources: vec![Source {
            event: GrowthEvent::AbilityHit,
            units: 3.0,
        }],
        at_max: vec![Effect::LevelUp { levels: 1 }],
        becomes,
        ..Growth::default()
    }]
}

fn shelf() -> Catalog {
    let tear = ItemSheet {
        growth: growth(None),
        ..part(TEAR, 400)
    };
    let staff = ItemSheet {
        growth: growth(Some(3)),
        ..made(2, 2900, &[(TEAR, 400)])
    };
    let grown = ItemSheet {
        category: Category::Transformed,
        ..item(3, 2900)
    };
    let starter = ItemSheet {
        category: Category::Starter,
        ..item(20, 450)
    };
    let mut sheets = vec![
        basic_boots(),
        boots(3001),
        part(SWORD, 1000),
        tear,
        staff,
        grown,
        starter,
        made(1, 3000, &[(SWORD, 1000)]),
    ];
    sheets.extend((4..=9).map(|id| item(id, 3000)));
    catalog(sheets)
}

fn player(minute: f64, gold: f64, owned: &[u32]) -> Player {
    Player {
        lane: Lane::Middle,
        minute,
        gold,
        earned: advisor::economy::income::gold_at(Lane::Middle, minute).max(gold),
        owned: owned
            .iter()
            .map(|&id| Owned { id, since: minute })
            .collect(),
        ..Player::default()
    }
}

fn ids(timeline: &Timeline, catalog: &Catalog, minute: f64) -> Vec<u32> {
    let held = timeline.held_at(catalog, minute);
    held.items().iter().map(|i| i.id).collect()
}

#[test]
fn parts_are_bought_on_the_way_and_used_up_by_the_item() {
    let catalog = shelf();
    let player = player(5.0, 1000.0, &[]);
    let line = Timeline::run(&catalog, &player, &[1], Opening::At(5.0), 30.0);
    assert_eq!(ids(&line, &catalog, 5.0), [SWORD]);
    let &(id, ready) = line.completions().first().expect("the item is completed");
    assert_eq!(id, 1);
    assert_eq!(ids(&line, &catalog, ready), [1]);
    // Never before the gold for the whole of it is there.
    let gold = |at| 1000.0 + projected_gold(Lane::Middle, 5.0, player.earned, at) - player.earned;
    assert!(gold(ready) >= 3000.0);
}

#[test]
fn nothing_is_bought_between_trips() {
    let catalog = shelf();
    let player = player(5.0, 0.0, &[]);
    let line = Timeline::run(&catalog, &player, &[1], Opening::At(8.0), 30.0);
    assert!(ids(&line, &catalog, 7.9).is_empty());
    assert_eq!(ids(&line, &catalog, 8.0), [SWORD]);
}

#[test]
fn the_starting_item_is_sold_when_its_place_is_needed() {
    let catalog = shelf();
    let player = player(20.0, 20_000.0, &[20, 4, 5, 6, 7, 8]);
    let line = Timeline::run(&catalog, &player, &[9], Opening::At(20.0), 30.0);
    assert_eq!(line.sold(), [20]);
    assert_eq!(ids(&line, &catalog, 20.0), [4, 5, 6, 7, 8, 9]);
}

#[test]
fn boots_kept_apart_leave_six_places_for_items() {
    let catalog = shelf();
    let mut player = player(20.0, 40_000.0, &[3001, 4, 5, 6, 7, 8]);
    let full = Timeline::run(&catalog, &player, &[9], Opening::At(20.0), 30.0);
    assert!(!full.held_at(&catalog, 25.0).has(9));
    player.slots = Slots {
        total: 6,
        boots_apart: true,
    };
    let apart = Timeline::run(&catalog, &player, &[9], Opening::At(20.0), 30.0);
    assert!(apart.held_at(&catalog, 25.0).has(9));
}

#[test]
fn stacks_pile_up_from_the_part_and_the_item_turns() {
    let catalog = shelf();
    let player = player(4.0, 400.0, &[]);
    let line = Timeline::run(&catalog, &player, &[2], Opening::At(4.0), 45.0);
    let stacks = |minute: f64| {
        let held = line.held_at(&catalog, minute);
        held.items()
            .iter()
            .find(|i| i.id == 2 || i.id == TEAR)
            .map(|i| i.units)
    };
    assert_eq!(stacks(4.0), Some(0.0));
    assert!(stacks(9.0) > Some(0.0));
    assert!(stacks(14.0) > stacks(9.0));
    // 448 s of perfect play is about 16 minutes of real play.
    assert!(line.held_at(&catalog, 19.0).has(TEAR) || line.held_at(&catalog, 19.0).has(2));
    let late = line.held_at(&catalog, 44.0);
    assert!(late.has(3) && !late.has(2), "{late:?}");
}

#[test]
fn a_full_inventory_never_sells_what_the_item_is_made_of() {
    let recipe = [(30, 900), (31, 900), (32, 900)];
    let mut sheets = vec![made(2000, 3200, &recipe)];
    sheets.extend(recipe.iter().map(|&(id, price)| part(id, price)));
    sheets.extend((4..=7).map(|id| item(id, 3000)));
    let catalog = catalog(sheets);
    // Two places are left for an item made of three parts: the third cannot be held apart.
    let player = player(20.0, 2800.0, &[4, 5, 6, 7]);
    let run = Timeline::run(&catalog, &player, &[2000], Opening::At(20.0), 40.0);
    assert!(run.sold().is_empty(), "sold {:?}", run.sold());
    assert_eq!(run.completions().first().map(|c| c.0), Some(2000));
    // Two parts wait in the bag; the whole item uses them up and is bought outright.
    assert!(run.completions()[0].1 < 25.0, "{:?}", run.completions());
}
