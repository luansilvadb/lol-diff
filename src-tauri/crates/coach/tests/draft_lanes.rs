//! Lanes nobody told, and champions met in more than one.

mod common;

use coach::draft::Draft;
use coach::Lane::{Jungle, Middle, Support, Top};
use common::strengths::{damage, middle, proven, Hand};

/// The same draft, and nobody says who plays where.
fn untold(mut draft: Draft) -> Draft {
    for one in draft.allies.iter_mut().chain(&mut draft.enemies) {
        one.lane = None;
    }
    draft
}

#[test]
fn lanes_nobody_told_are_those_people_usually_play() {
    let hand = Hand::new().with("Me", Middle, 0.0, 0.0);
    let hand = hand.against("Me", "MIDDLE2", Middle, proven(200.0));
    let enemies = [("SUPPORT1", Support), ("MIDDLE2", Middle), ("TOP1", Top)];
    let told = middle(&[], &enemies);
    for draft in [untold(told.clone()), told] {
        assert_eq!(hand.table.note(&draft, "Me", &damage).wins, 2.0);
    }
}

#[test]
fn who_plays_two_lanes_goes_where_nobody_else_does() {
    let hand = Hand::new().with("Flex", Jungle, 0.0, 0.0);
    let hand = hand.with("Flex", Top, 0.0, 0.0);
    let mut table = hand.against("JUNGLE1", "Flex", Jungle, proven(200.0)).table;
    let top = table.lanes[0].champions.get_mut("Flex");
    top.expect("put there").matches = 900;
    let facing = |enemies: &[(&str, coach::Lane)]| {
        let mut draft = untold(middle(&[], enemies));
        draft.lane = Jungle;
        table.note(&draft, "JUNGLE1", &damage).wins
    };
    assert_eq!(facing(&[("Flex", Top)]), 0.0, "alone, it goes to the top");
    assert_eq!(facing(&[("Flex", Top), ("TOP1", Top)]), 2.0);
}

#[test]
fn the_lane_of_a_champion_is_where_it_is_met_most() {
    let hand = Hand::new().with("Flex", Top, 0.0, 0.0);
    let mut table = hand.with("Flex", Support, 0.0, 0.0).table;
    let support = table.lanes[4].champions.get_mut("Flex");
    support.expect("put there").matches = 501;
    assert_eq!(table.main_lane("Flex"), Some(Support));
    assert_eq!(table.main_lane("Nobody"), None);
}
