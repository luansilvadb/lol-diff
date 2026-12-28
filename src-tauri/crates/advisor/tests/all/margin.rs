//! The rarer a choice, the further ahead it has to be, where one of a kind is taken. Of items
//! nothing is asked: the path still holds against them what it is given, here by hand.

use std::collections::BTreeMap;

use advisor::{
    advise, handicap, item_handicap, Advice, Catalog, Handicap, Owned, Request, ITEM_MARGIN, MARGIN,
};

use crate::common::*;

const PART: u32 = 40;

fn shelf() -> Catalog {
    catalog(vec![
        part(PART, 1200),
        item(1, 3000),
        made(2, 3000, &[(PART, 1200)]),
        item(3, 3000),
    ])
}

/// What item 2 has to prove in the paths given by hand.
const COST: f64 = 0.25;

fn held(cost: f64) -> Handicap {
    Handicap {
        places: [
            BTreeMap::from([(2, cost)]),
            BTreeMap::new(),
            BTreeMap::new(),
        ],
        ..Handicap::default()
    }
}

fn rarely() -> Handicap {
    held(COST)
}

fn asked(handicap: Handicap) -> Request {
    Request {
        candidates: Some(vec![1, 2, 3]),
        handicap,
        ..request(8.0, 0.0, 1.0)
    }
}

/// Items 1 and 3 give 20 and 5 seconds, item 2 as many as `second`.
fn told(second: f64, request: &Request) -> Advice {
    let fights = sum(&[(1, 20.0), (2, second), (3, 5.0)]);
    advise(&shelf(), &fights, request, &config())
}

/// Ahead of item 1 by half of what item 2 has to prove.
fn even() -> f64 {
    20.0 + COST / 2.0
}

const CLEAR: f64 = 60.0;

#[test]
fn a_choice_made_once_in_fifty_has_to_be_the_margin_times_ln_50_ahead() {
    assert_eq!(MARGIN, 0.06);
    // ln 50 = 3.912023, ln 5 = 1.609438.
    assert!((handicap(500.0, 10.0) - 0.234_721).abs() < 1e-6);
    assert!((handicap(500.0, 100.0) - 0.096_566).abs() < 1e-6);
    assert_eq!(
        handicap(500.0, 500.0),
        0.0,
        "as common as the most common one"
    );
    assert_eq!(handicap(500.0, 0.0), 0.0, "nothing is known of it");
}

#[test]
fn an_item_has_nothing_to_prove_however_rare_it_is() {
    assert_eq!(ITEM_MARGIN, 0.0);
    let cost = item_handicap(1000.0, 1.0);
    assert_eq!(cost, 0.0);
    let order = told(even(), &asked(held(cost))).order;
    assert_eq!(order[0], 2, "the fights alone say which comes first");
}

#[test]
fn in_a_near_tie_a_path_holds_what_it_is_given_against_an_item() {
    let by_the_fights = told(even(), &asked(Handicap::default())).order;
    assert_eq!(by_the_fights[0], 2);
    assert_eq!(told(even(), &asked(rarely())).order[..2], [1, 2]);
}

#[test]
fn a_clear_lead_beats_how_often_it_was_made() {
    assert_eq!(told(CLEAR, &asked(rarely())).order[0], 2);
}

#[test]
fn with_nothing_known_of_how_often_nothing_is_held_against_anything() {
    let known = told(even(), &asked(Handicap::default()));
    let empty = Request {
        handicap: Handicap::default(),
        ..asked(rarely())
    };
    assert_eq!(told(even(), &empty), known);
}

#[test]
fn what_is_told_of_a_path_is_what_the_fights_say_of_it() {
    let free = told(CLEAR, &asked(Handicap::default()));
    let held = told(CLEAR, &asked(rarely()));
    assert_eq!(held.order, free.order);
    assert!(
        (held.gain - free.gain).abs() < 1e-9,
        "{} {}",
        held.gain,
        free.gain
    );
}

#[test]
fn the_item_somebody_began_is_not_swapped_for_how_rare_it_is() {
    let before = told(CLEAR, &asked(Handicap::default())).previous;
    let mut now = asked(rarely());
    now.player = request(9.0, 0.0, 1.0).player;
    now.player.owned = vec![Owned {
        id: PART,
        since: 8.5,
    }];
    now.previous = Some(before);
    now.situation.enemy_items = 3;
    assert_eq!(told(even(), &now).order[0], 2);
}
