//! The rarer a choice, the further ahead it has to be: where the fights hardly tell two apart,
//! what more players made wins, and a clear lead wins whatever they made.

use std::collections::BTreeMap;

use advisor::{advise, handicap, Advice, Catalog, Handicap, Owned, Request};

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

/// Item 2 is made first by one in fifty of those who make item 1 first.
fn rarely() -> Handicap {
    let cost = handicap(500.0, 10.0);
    Handicap {
        places: [BTreeMap::from([(2, cost)]), BTreeMap::new(), BTreeMap::new()],
        ..Handicap::default()
    }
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
    20.0 + handicap(500.0, 10.0) / 2.0
}

const CLEAR: f64 = 60.0;

#[test]
#[ignore = "the margin is still 0, see margin.rs"]
fn what_is_as_common_as_the_most_common_has_nothing_to_prove() {
    assert_eq!(handicap(500.0, 500.0), 0.0);
    assert_eq!(handicap(500.0, 0.0), 0.0, "nothing is known of it");
    let [some, few] = [handicap(500.0, 100.0), handicap(500.0, 10.0)];
    assert!(0.0 < some && some < few, "{some} {few}");
}

#[test]
#[ignore = "the margin is still 0, see margin.rs"]
fn in_a_near_tie_the_more_tried_one_is_bought_first() {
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
    assert!((held.gain - free.gain).abs() < 1e-9, "{} {}", held.gain, free.gain);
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
