//! A recommendation is held: only something happening, and a clearly better path, change it.

mod common;

use advisor::{advise, Advice, Catalog, Owned, Previous, Request};
use common::*;

const HALF: u32 = 10;
const OTHER_HALF: u32 = 11;

fn shelf() -> Catalog {
    catalog(vec![
        part(HALF, 1500),
        part(OTHER_HALF, 1500),
        made(1, 3000, &[(HALF, 1500)]),
        made(2, 3000, &[(OTHER_HALF, 1500)]),
    ])
}

/// The first answer, then a later question with half of the first item in the bag and an item more
/// on the enemies, so that there is something to weigh.
fn later(first: f64, second: f64) -> (Advice, Request) {
    let judge = sum(&[(1, first), (2, second), (HALF, 1.0), (OTHER_HALF, 1.0)]);
    let advice = advise(&shelf(), &judge, &request(8.0, 0.0, 1.0), &config());
    let mut next = request(9.5, 0.0, 1.0);
    next.player.owned.push(Owned {
        id: HALF,
        since: 9.0,
    });
    next.situation.enemy_items = 1;
    next.previous = Some(advice.previous.clone());
    (advice, next)
}

#[test]
fn small_noise_in_the_judge_changes_nothing() {
    let (first, asked) = later(10.0, 9.6);
    assert_eq!(first.order[0], 1);
    for (a, b) in [(10.0, 10.3), (9.7, 10.2), (10.2, 9.5), (9.5, 10.5)] {
        let judge = sum(&[(1, a), (2, b), (HALF, 1.0), (OTHER_HALF, 1.0)]);
        let answer = advise(&shelf(), &judge, &asked, &config());
        assert!(answer.kept, "{a} {b}: {:?}", answer.order);
        assert_eq!(answer.order, first.order);
    }
}

#[test]
fn not_even_a_big_turn_leaves_a_half_bought_item() {
    let (_, asked) = later(10.0, 9.6);
    let turned = sum(&[(1, 2.0), (2, 25.0), (HALF, 0.2), (OTHER_HALF, 1.0)]);
    let answer = advise(&shelf(), &turned, &asked, &config());
    assert_eq!(answer.order[0], 1, "{:?}", answer.order);
}

#[test]
fn a_turn_without_gold_spent_changes_the_next_item() {
    let judge = sum(&[(1, 10.0), (2, 12.5)]);
    let asked = |half: bool| {
        let (_, mut next) = later(10.0, 9.6);
        if !half {
            next.player.owned.clear();
        }
        next
    };
    let empty = advise(&shelf(), &judge, &asked(false), &config());
    let started = advise(&shelf(), &judge, &asked(true), &config());
    assert_eq!(empty.order[0], 2, "{:?}", empty.order);
    assert_eq!(started.order[0], 1, "{:?}", started.order);
}

#[test]
fn a_quiet_match_is_not_even_searched_again() {
    let (first, mut asked) = later(10.0, 9.6);
    asked.situation.enemy_items = 0;
    let turned = sum(&[(1, 2.0), (2, 25.0)]);
    let answer = advise(&shelf(), &turned, &asked, &config());
    assert!(answer.kept);
    assert_eq!(answer.order, first.order);
    assert!(answer.runner_up.is_none());
    // The state it was weighed against stays, so that a slow drift still adds up.
    assert_eq!(answer.previous.minute, first.previous.minute);
}

#[test]
fn right_after_a_purchase_the_path_stays_put() {
    let (first, mut asked) = later(10.0, 9.6);
    asked.last_purchase = Some(asked.player.minute - 0.1);
    let turned = sum(&[(1, 2.0), (2, 25.0)]);
    let answer = advise(&shelf(), &turned, &asked, &config());
    assert_eq!(answer.order, first.order);
}

#[test]
fn what_was_completed_leaves_the_kept_path() {
    let (first, mut asked) = later(10.0, 9.6);
    asked.player.owned = vec![Owned {
        id: first.order[0],
        since: 9.0,
    }];
    let judge = sum(&[(1, 10.0), (2, 9.6)]);
    let answer = advise(&shelf(), &judge, &asked, &config());
    assert_eq!(answer.order, first.order[1..]);
}

#[test]
fn somebody_else_in_the_match_opens_the_whole_path() {
    let (first, _) = later(10.0, 9.6);
    let mut asked = request(0.0, 0.0, 1.0);
    asked.previous = Some(Previous {
        reopened: true,
        ..first.previous
    });
    let turned = sum(&[(1, 2.0), (2, 25.0)]);
    let answer = advise(&shelf(), &turned, &asked, &config());
    assert_eq!(answer.order[0], 2, "{:?}", answer.order);
    assert!(!answer.previous.reopened, "and only once");
}
