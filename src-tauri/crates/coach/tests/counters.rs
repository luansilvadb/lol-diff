//! Who a champion does well and badly against.

mod common;

use coach::counters::counters;
use coach::draft::Measured;
use coach::Lane::{Middle, Top};
use common::strengths::{proven, Hand};

fn names(hand: &Hand, champion: &str, lane: coach::Lane) -> Vec<(String, f64)> {
    let all = counters(&hand.table, champion, lane).into_iter();
    all.map(|one| (one.champion, one.met.gold.worth)).collect()
}

#[test]
fn the_best_to_face_comes_first_and_the_worst_last() {
    let hand = Hand::new()
        .with("Me", Middle, 0.0, 0.0)
        .against("Me", "MIDDLE1", Middle, proven(-300.0))
        .against("Me", "MIDDLE2", Middle, proven(200.0));
    let expected = [
        ("MIDDLE2".to_string(), 200.0),
        ("MIDDLE1".to_string(), -300.0),
    ];
    assert_eq!(names(&hand, "Me", Middle), expected);
    // The other one of the pair is told the opposite.
    assert_eq!(names(&hand, "MIDDLE1", Middle), [("Me".to_string(), 300.0)]);
}

#[test]
fn what_chance_alone_may_give_is_not_told() {
    let unsure = Measured {
        worth: 200.0,
        margin: 210.0,
    };
    let hand = Hand::new().against("MIDDLE1", "MIDDLE2", Middle, unsure);
    assert!(names(&hand, "MIDDLE1", Middle).is_empty());
}

#[test]
fn nobody_is_named_where_who_faces_whom_changes_nothing() {
    let hand = Hand::new().against("MIDDLE1", "MIDDLE2", Middle, proven(200.0));
    assert!(names(&hand, "TOP1", Top).is_empty());
    assert!(names(&hand, "Nobody", Middle).is_empty());
}
