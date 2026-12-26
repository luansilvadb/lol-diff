//! Champions out of their usual lane, and lanes nobody told.

mod common;

use coach::draft::{Draft, Taken};
use coach::Lane;
use common::pairs::{middle, note, Hand};

#[test]
fn a_champion_out_of_its_lane_is_as_strong_as_in_its_own() {
    let table = Hand::new()
        .with("Stray", "TOP", [0.0, 0.0, 1.0])
        .with("Me", "MIDDLE", [0.0; 3])
        .against("Me", "Stray", [0.0, 0.0, -3.0])
        .table();
    let draft = middle(&[], &[]);
    assert!(table
        .notes(&draft)
        .iter()
        .all(|note| note.champion != "Stray"));
    assert!(note(&table, &draft, "Stray").strength[2] > 0.5);
    // Played in the middle against me, it hurts as it does from the top lane.
    let facing = |enemy| note(&table, &middle(&[], &[(enemy, Lane::Middle)]), "Me").scenes[2];
    assert!(facing("Stray") < facing("MIDDLE1") - 1.0);
    assert!(table.note(&draft, "Nobody").is_none());
}

#[test]
fn lanes_nobody_told_are_those_people_usually_play() {
    let table = Hand::new()
        .with("Me", "MIDDLE", [0.0; 3])
        .against("Me", "MIDDLE2", [2.0, 0.0, 0.0])
        .table();
    let enemies = ["SUPPORT1", "MIDDLE2", "TOP1"];
    let told = middle(
        &[],
        &[
            ("SUPPORT1", Lane::Support),
            ("MIDDLE2", Lane::Middle),
            ("TOP1", Lane::Top),
        ],
    );
    let untold = enemies
        .map(|id| Taken {
            champion: id.to_string(),
            lane: None,
        })
        .to_vec();
    let untold = Draft {
        enemies: untold,
        ..told.clone()
    };
    assert_eq!(note(&table, &untold, "Me"), note(&table, &told, "Me"));
}
