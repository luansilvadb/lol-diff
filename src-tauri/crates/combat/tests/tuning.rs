//! The knobs: reachable by number, within their range, and each one changes something.

mod common;

use combat::{simulate, simulate_tuned, Scene, Tuning, KNOBS};
use common::profiles::five;

#[test]
fn every_knob_is_read_and_written_by_its_number() {
    assert!(KNOBS.len() <= 10, "{}", KNOBS.len());
    for (index, knob) in KNOBS.iter().enumerate() {
        let mut tuning = Tuning::default();
        let usual = tuning.get(index);
        assert!((knob.least..=knob.most).contains(&usual), "{}", knob.name);
        let named = |other: &&combat::Knob| other.name == knob.name;
        assert_eq!(KNOBS.iter().filter(named).count(), 1, "{}", knob.name);
        tuning.set(index, knob.least);
        assert_eq!(tuning.get(index), knob.least);
        // Out of range stops at the end of it, and what is no number changes nothing.
        tuning.set(index, 1.0e9);
        assert_eq!(tuning.get(index), knob.most);
        tuning.set(index, f64::NAN);
        assert_eq!(tuning.get(index), knob.most);
        tuning.set(index, usual);
        assert_eq!(tuning, Tuning::default());
    }
    let mut tuning = Tuning::default();
    tuning.set(KNOBS.len(), 1.0);
    assert_eq!(tuning, Tuning::default());
}

#[test]
fn every_knob_changes_some_fight() {
    let mut mine = five();
    mine[0].stats.move_speed += 60.0;
    mine[2].stats.health -= 700.0;
    let at = |scene, tuning: &Tuning| match simulate_tuned(scene, &mine, &five(), tuning) {
        Ok(outcome) => outcome.margin,
        Err(error) => panic!("{error}"),
    };
    for (index, knob) in KNOBS.iter().enumerate() {
        let moved = [Scene::Lane, Scene::TeamFight].into_iter().any(|scene| {
            let ends = [knob.least, knob.most].map(|value| {
                let mut tuning = Tuning::default();
                tuning.set(index, value);
                at(scene, &tuning)
            });
            (ends[0] - ends[1]).abs() > 1.0e-3
        });
        assert!(moved, "{} changes nothing", knob.name);
    }
}

#[test]
fn the_usual_fight_is_the_one_with_the_usual_numbers() {
    let (mine, theirs) = (five(), five());
    let tuned = simulate_tuned(Scene::Lane, &mine, &theirs, &Tuning::default());
    assert_eq!(simulate(Scene::Lane, &mine, &theirs), tuned);
}
