//! What the table of strength is besides its numbers: fair to both sides, without a trace of the
//! matches, and never judged by the ones it was made from.

mod common;

use coach::draft::measure::{ahead, measure, Made, Played};
use coach::draft::Strength;
use coach::Lane::Top;
use common::drawn::{alike, matches, no_pair, no_team, World};
use common::strengths::{damage, proven, Hand};
use gamedata::DamageType;

fn made(played: &[Played]) -> Made {
    measure(played, &damage, 1, 4)
}

fn drawn(seed: u64) -> Vec<Played> {
    let world = World {
        own: alike,
        pair: no_pair,
        team: no_team,
    };
    matches(&world, 4_000, seed)
}

#[test]
fn two_teams_alike_are_worth_nothing_and_the_other_side_is_the_opposite() {
    let hand = Hand::new().with("Strong", Top, 3.0, 200.0);
    let hand = hand.against("Strong", "TOP1", Top, proven(100.0));
    let table: Strength = hand.one_type(DamageType::Ad, -4.0).table;
    let usual = ["TOP1", "JUNGLE1", "MIDDLE1", "BOTTOM1", "SUPPORT1"].map(String::from);
    let of = |sides: [&[String; 5]; 2]| ahead(&table, &sides.map(Clone::clone), &damage);
    let alike = of([&usual, &usual]);
    assert_eq!((alike.whole(), alike.gold), (0.0, [0.0; 5]));
    let mut better = usual.clone();
    better[0] = "Strong".to_string();
    assert_eq!(of([&better, &usual]).whole(), 4.0);
    assert_eq!(of([&usual, &better]).whole(), -4.0);
    assert_eq!(of([&better, &usual]).gold[0], 200.0);
    better[2] = "Mage".to_string();
    assert_eq!(
        of([&better, &usual]).whole(),
        8.0,
        "the others deal only physical damage"
    );
}

#[test]
fn nothing_tells_a_match_from_another_in_the_table() {
    let played = drawn(9);
    let made = made(&played);
    let text = serde_json::to_string(&made.table).expect("a table is JSON");
    assert!(!text.contains("CODE"), "the code of a match");
    let read: Strength = serde_json::from_str(&text).expect("what was just written");
    assert_eq!(read, made.table);
    let counted: u32 = made.table.patches.iter().map(|(_, matches)| matches).sum();
    assert_eq!((counted, made.table.patches.len()), (4_000, 6));
}

#[test]
fn half_of_the_matches_are_hidden_whatever_their_order() {
    let mut played = drawn(10);
    let hidden = played.iter().filter(|one| one.is_hidden(1)).count();
    assert!((1_850..2_150).contains(&hidden), "{hidden} of 4000");
    let other = played
        .iter()
        .filter(|one| one.is_hidden(1) != one.is_hidden(2))
        .count();
    assert!(
        (1_850..2_150).contains(&other),
        "another draw hides others: {other}"
    );
    let before = made(&played);
    played.reverse();
    let after = made(&played);
    assert_eq!(before.proof.matches, hidden);
    assert_eq!(after.proof.matches, hidden);
    assert_eq!(before.choice, after.choice);
}
