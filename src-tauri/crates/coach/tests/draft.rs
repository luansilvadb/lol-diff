//! What must be true of the notes of any draft, over tables written by hand.

mod common;

use coach::draft::{Draft, DraftTable};
use coach::Lane;
use common::pairs::{five, middle, note, Hand};

const ENEMIES: [&str; 5] = ["TOP1", "JUNGLE1", "MIDDLE1", "BOTTOM1", "SUPPORT1"];

fn place(table: &DraftTable, draft: &Draft, champion: &str) -> usize {
    let notes = table.notes(draft);
    let found = notes.iter().position(|note| note.champion == champion);
    found.unwrap_or_else(|| panic!("{champion} is not a pick of this draft"))
}

#[test]
fn good_in_lane_and_bad_for_the_rest_loses_to_a_balanced_pick() {
    let hand = Hand::new().with("Laner", "MIDDLE", [2.0, -0.5, -2.5]).with(
        "Balanced",
        "MIDDLE",
        [0.4, 0.2, 0.4],
    );
    let draft = middle(&[], &five(ENEMIES));
    let table = hand.table();
    let (laner, balanced) = (
        note(&table, &draft, "Laner"),
        note(&table, &draft, "Balanced"),
    );
    assert!(
        laner.scenes[0] > balanced.scenes[0],
        "the lane alone would choose the other one"
    );
    assert!(balanced.seconds > laner.seconds);
    assert!(place(&table, &draft, "Balanced") < place(&table, &draft, "Laner"));
}

#[test]
fn another_enemy_out_of_my_lane_changes_the_note() {
    let table = Hand::new()
        .with("Me", "MIDDLE", [0.0; 3])
        .against("Me", "BOTTOM2", [0.0, 0.5, 1.5])
        .table();
    let mut enemies = ENEMIES;
    let before = note(&table, &middle(&[], &five(enemies)), "Me");
    enemies[3] = "BOTTOM2";
    let after = note(&table, &middle(&[], &five(enemies)), "Me");
    assert!(
        after.seconds > before.seconds + 1.0,
        "{} and then {}",
        before.seconds,
        after.seconds
    );
    assert_eq!(after.scenes[0], before.scenes[0], "the lane is the same");
}

#[test]
fn an_ally_changes_the_note_too() {
    let table = Hand::new()
        .with("Me", "MIDDLE", [0.0; 3])
        .beside("Me", "JUNGLE2", [0.0, 0.0, 2.0])
        .table();
    let with = |ally| {
        note(
            &table,
            &middle(&[(ally, Lane::Jungle)], &five(ENEMIES)),
            "Me",
        )
        .seconds
    };
    assert!(with("JUNGLE2") > with("JUNGLE1") + 1.0);
}

#[test]
fn whoever_is_unknown_counts_as_the_mean_of_who_usually_comes() {
    let table = Hand::new()
        .with("Me", "MIDDLE", [0.5, 0.0, 0.5])
        .against("Me", "TOP1", [0.0, 0.3, 1.0])
        .against("Me", "TOP2", [0.0, -0.1, -2.0])
        .table();
    let sum = |enemies: &[(&str, Lane)]| -> f64 {
        note(&table, &middle(&[], enemies), "Me")
            .scenes
            .iter()
            .sum()
    };
    let known = (sum(&[("TOP1", Lane::Top)]) + sum(&[("TOP2", Lane::Top)])) / 2.0;
    assert!(
        (sum(&[]) - known).abs() < 1e-9,
        "{} against {known}",
        sum(&[])
    );
}

#[test]
fn every_pick_shown_makes_the_note_surer() {
    let mut hand = Hand::new().with("Me", "MIDDLE", [0.0; 3]);
    for (at, enemy) in ENEMIES.into_iter().enumerate() {
        hand = hand.against("Me", enemy, [0.0, 0.0, 1.0 + at as f64]);
    }
    let table = hand.beside("Me", "SUPPORT1", [0.0, 0.0, 1.0]).table();
    let all = five(ENEMIES);
    let mut before = note(&table, &middle(&[], &[]), "Me").certainty;
    assert_eq!(before, 0.0);
    for count in 1..=all.len() {
        let now = note(&table, &middle(&[], &all[..count]), "Me").certainty;
        assert!(now > before, "{count} enemies: {now} after {before}");
        before = now;
    }
    let whole = note(&table, &middle(&[("SUPPORT1", Lane::Support)], &all), "Me").certainty;
    assert!(before < 1.0 && (whole - 1.0).abs() < 1e-9);
}

#[test]
fn the_first_to_pick_takes_who_loses_least_at_worst() {
    // Both are as good on average; one of them has an enemy that ruins it.
    let table = Hand::new()
        .with("Safe", "MIDDLE", [0.0; 3])
        .with("Risky", "MIDDLE", [0.0; 3])
        .against("Risky", "MIDDLE1", [3.0, 0.0, 0.0])
        .against("Risky", "MIDDLE2", [-3.0, 0.0, 0.0])
        .table();
    let first = middle(&[], &[]);
    assert!(note(&table, &first, "Safe").seconds > note(&table, &first, "Risky").seconds);
    // With everybody shown there is nothing left to fear.
    let last = middle(&[], &five(ENEMIES));
    assert!(note(&table, &last, "Risky").seconds > note(&table, &last, "Safe").seconds);
}

#[test]
fn nobody_banned_or_taken_is_suggested_nor_feared() {
    let table = Hand::new()
        .with("Me", "MIDDLE", [0.0; 3])
        .against("Me", "MIDDLE2", [-4.0, 0.0, 0.0])
        .table();
    let free = middle(&[], &[]);
    let banned = Draft {
        banned: vec!["middle2".to_string()],
        ..free.clone()
    };
    assert!(table
        .notes(&banned)
        .iter()
        .all(|note| note.champion != "MIDDLE2"));
    assert!(note(&table, &banned, "Me").seconds > note(&table, &free, "Me").seconds);
    let taken = middle(&[("MIDDLE1", Lane::Top)], &[]);
    assert!(table
        .notes(&taken)
        .iter()
        .all(|note| note.champion != "MIDDLE1"));
}

#[test]
fn a_great_strength_does_not_outweigh_the_whole_draft() {
    let mut hand = Hand::new()
        .with("Giant", "MIDDLE", [0.0, 0.0, 40.0])
        .with("Fits", "MIDDLE", [0.0; 3]);
    for enemy in ENEMIES {
        hand = hand.against("Fits", enemy, [0.0, 0.0, 3.0]);
    }
    let table = hand.table();
    assert_eq!(place(&table, &middle(&[], &[]), "Giant"), 0);
    assert_eq!(place(&table, &middle(&[], &five(ENEMIES)), "Fits"), 0);
}
