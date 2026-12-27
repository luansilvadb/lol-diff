//! What must be true of the notes of any draft, over tables written by hand.

mod common;

use coach::draft::{Draft, Note, Source, Strength};
use coach::Lane::{Bottom, Jungle, Middle, Support, Top};
use common::strengths::{damage, middle, proven, team, Hand};
use gamedata::DamageType;

fn note(table: &Strength, draft: &Draft, champion: &str) -> Note {
    table.note(draft, champion, &damage)
}

fn place(table: &Strength, draft: &Draft, champion: &str) -> usize {
    let notes = table.notes(draft, &damage);
    let found = notes.iter().position(|note| note.champion == champion);
    found.unwrap_or_else(|| panic!("{champion} is not a pick of this draft"))
}

#[test]
fn another_enemy_in_my_lane_changes_the_note() {
    let hand = Hand::new().with("Me", Middle, 0.5, 0.0);
    let hand = hand.against("Me", "MIDDLE1", Middle, proven(300.0));
    let table = hand.against("Me", "MIDDLE2", Middle, proven(-200.0)).table;
    let facing = |enemy| note(&table, &middle(&[], &[(enemy, Middle)]), "Me").wins;
    assert!((facing("MIDDLE1") - 3.5).abs() < 1e-9);
    assert!((facing("MIDDLE2") + 1.5).abs() < 1e-9);
    // Nobody shown there yet: what it usually wins. Elsewhere, who it is changes nothing.
    assert_eq!(note(&table, &middle(&[], &[]), "Me").wins, 0.5);
    let elsewhere = middle(&[], &[("MIDDLE1", Top)]);
    assert_eq!(note(&table, &elsewhere, "Me").wins, 0.5);
}

#[test]
fn both_sides_of_a_lane_are_told_the_same_of_who_they_meet() {
    let hand = Hand::new().against("MIDDLE1", "MIDDLE2", Middle, proven(250.0));
    let of = |me: &str, enemy| note(&hand.table, &middle(&[], &[(enemy, Middle)]), me).wins;
    assert_eq!(of("MIDDLE1", "MIDDLE2"), 2.5);
    assert_eq!(of("MIDDLE2", "MIDDLE1"), -2.5);
}

#[test]
fn who_leads_the_lane_and_loses_the_match_comes_after_a_balanced_pick() {
    let table = Hand::new()
        .with("Laner", Middle, -1.0, 400.0)
        .with("Balanced", Middle, 0.8, 50.0)
        .table;
    let draft = middle(&[], &[]);
    let lane = |champion| note(&table, &draft, champion).parts[0].wins;
    assert!(
        lane("Laner") > lane("Balanced") + 3.0,
        "the lane alone says otherwise"
    );
    assert!(place(&table, &draft, "Balanced") < place(&table, &draft, "Laner"));
}

#[test]
fn the_damage_of_a_team_counts_only_when_all_of_it_is_of_one_type() {
    let hand = Hand::new().with("Me", Middle, 0.0, 0.0);
    let hand = hand.with("Mage", Middle, 0.0, 0.0);
    let table = hand.one_type(DamageType::Ad, -4.0).table;
    let with = |allies: &[(&str, coach::Lane)], me: &str| note(&table, &middle(allies, &[]), me);
    let all = [("TOP1", Top), ("JUNGLE1", Jungle), ("BOTTOM1", Bottom)];
    assert_eq!(with(&all, "Me").wins, -4.0);
    let from = Source::OneType(DamageType::Ad);
    assert!(with(&all, "Me").parts.iter().any(|part| part.from == from));
    assert_eq!(
        with(&all, "Mage").wins,
        0.0,
        "I am the one who deals magic damage"
    );
    for other in ["Mage", "New"] {
        let mixed = [("TOP1", Top), (other, Jungle), ("BOTTOM1", Bottom)];
        assert_eq!(with(&mixed, "Me").wins, 0.0, "{other} in the jungle");
    }
    assert_eq!(with(&all[..2], "Me").wins, 0.0, "somebody is still to pick");
    let [top, jungle, bottom] = all;
    let mage = [top, jungle, bottom, ("Mage", Support)];
    assert_eq!(
        with(&mage, "Me").wins,
        -4.0,
        "what the support deals changes nothing"
    );
}

#[test]
fn a_support_is_not_told_of_the_damage_of_the_others() {
    let table = Hand::new().one_type(DamageType::Ad, -4.0).table;
    let mut draft = middle(&[], &[]);
    draft.lane = Support;
    draft.allies = team(&[
        ("TOP1", Top),
        ("JUNGLE1", Jungle),
        ("MIDDLE1", Middle),
        ("BOTTOM1", Bottom),
    ]);
    assert_eq!(note(&table, &draft, "SUPPORT1").wins, 0.0);
}

#[test]
fn what_is_not_proven_of_the_damage_does_not_count() {
    let mut table = Hand::new().one_type(DamageType::Ad, -4.0).table;
    table.physical.wins.margin = 4.5;
    let allies = [("TOP1", Top), ("JUNGLE1", Jungle), ("BOTTOM1", Bottom)];
    assert_eq!(note(&table, &middle(&allies, &[]), "MIDDLE1").wins, 0.0);
}

#[test]
fn the_parts_of_a_note_add_up_to_it_and_name_what_they_count() {
    let hand = Hand::new().with("Me", Middle, 1.5, 200.0);
    let hand = hand.against("Me", "MIDDLE1", Middle, proven(100.0));
    let table = hand.one_type(DamageType::Ad, -4.0).table;
    let allies = [("TOP1", Top), ("JUNGLE1", Jungle), ("BOTTOM1", Bottom)];
    let told = note(&table, &middle(&allies, &[("MIDDLE1", Middle)]), "Me");
    let parts: Vec<(f64, Source)> = told
        .parts
        .iter()
        .map(|part| (part.wins, part.from.clone()))
        .collect();
    let against = Source::Against {
        champion: "MIDDLE1".to_string(),
        gold: 100.0,
    };
    let expected = [
        (2.0, Source::Lane { gold: 200.0 }),
        (-0.5, Source::Later),
        (1.0, against),
        (-4.0, Source::OneType(DamageType::Ad)),
    ];
    assert_eq!(parts, expected);
    assert_eq!(told.wins, -1.5);
}

#[test]
fn a_champion_met_too_little_counts_as_the_usual_pick() {
    let table = Hand::new().with("Good", Middle, 1.0, 0.0).table;
    let draft = middle(&[], &[("MIDDLE1", Middle)]);
    let unknown = note(&table, &draft, "Newcomer");
    assert_eq!(
        (unknown.wins, unknown.own, unknown.parts.len()),
        (0.0, None, 0)
    );
    assert!(note(&table, &draft, "Good").own.is_some());
    let notes = table.notes(&draft, &damage);
    assert!(notes.iter().all(|note| note.champion != "Newcomer"));
}

#[test]
fn nobody_banned_or_taken_is_suggested() {
    let table = Hand::new().table;
    let names = |draft: &Draft| -> Vec<String> {
        let notes = table.notes(draft, &damage).into_iter();
        notes.map(|note| note.champion).collect()
    };
    assert_eq!(names(&middle(&[], &[])).len(), 2);
    let banned = Draft {
        banned: vec!["middle2".to_string()],
        ..middle(&[], &[])
    };
    assert_eq!(names(&banned), ["MIDDLE1"]);
    assert_eq!(names(&middle(&[("MIDDLE1", Top)], &[])), ["MIDDLE2"]);
    assert_eq!(names(&middle(&[], &[("MIDDLE1", Middle)])), ["MIDDLE2"]);
}
