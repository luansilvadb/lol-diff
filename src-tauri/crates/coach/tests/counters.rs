//! Who a champion does well and badly against.

mod common;

use coach::counters::counters;
use coach::Lane;
use common::pairs::Hand;

#[test]
fn the_best_to_face_comes_first_and_the_worst_last() {
    let table = Hand::new()
        .with("Me", "MIDDLE", [0.0; 3])
        .against("Me", "MIDDLE1", [2.0, 0.0, 0.5])
        .against("Me", "MIDDLE2", [-1.0, 0.0, -2.0])
        .table();
    let all = counters(&table, "Me", Lane::Middle);
    let names: Vec<&str> = all.iter().map(|one| one.champion.as_str()).collect();
    assert_eq!(
        names,
        ["MIDDLE1", "MIDDLE2"],
        "nobody faces themselves, nor another lane"
    );
    assert!(all[0].in_lane > 0.0 && all[1].in_the_rest < 0.0);
}

#[test]
fn who_is_hard_for_everybody_is_no_counter_of_mine() {
    let mut hand = Hand::new().with("Me", "MIDDLE", [0.0; 3]);
    for me in ["Me", "MIDDLE1", "MIDDLE2"] {
        hand = hand.against(me, "MIDDLE1", [-5.0, 0.0, -5.0]);
    }
    let all = counters(&hand.table(), "Me", Lane::Middle);
    assert!(all.iter().all(|one| one.seconds().abs() < 1e-9), "{all:?}");
}

#[test]
fn nobody_faces_a_champion_the_table_does_not_know() {
    assert!(counters(&Hand::new().table(), "Nobody", Lane::Top).is_empty());
}
