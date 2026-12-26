//! What the notes of the ten champions are worth beside matches really played.

mod common;

use coach::draft::{guesses, prove, Guess, Played};
use common::pairs::{Hand, LANES};

const USUAL: [&str; 5] = ["TOP1", "JUNGLE1", "MIDDLE1", "BOTTOM1", "SUPPORT1"];

fn played(blue: [&str; 5], won: usize) -> Played {
    let gold = |ahead: f64| [[ahead, 9.0]; 5];
    Played {
        sides: [blue, USUAL].map(|side| side.map(String::from)),
        won,
        at14: Some([gold(5200.0), gold(5000.0)]),
    }
}

/// The same five, with another top laner.
fn with_top(top: &str) -> [&str; 5] {
    let mut side = USUAL;
    side[0] = top;
    side
}

#[test]
fn the_side_with_the_better_champion_is_ahead_there_and_in_the_match() {
    let table = Hand::new()
        .with("Strong", LANES[0], [2.0, 0.0, 1.0])
        .table();
    let all = [played(with_top("Strong"), 0), played(USUAL, 0)];
    let told = guesses(&table, &all, 2);
    let [Some(strong), Some(alike)] = told[..] else {
        panic!("{told:?}")
    };
    assert!(strong.whole > 0.0 && strong.lanes[0] > 0.0);
    assert!(strong.lanes[1..].iter().all(|lane| lane.abs() < 1e-9));
    assert!(alike.whole.abs() < 1e-9);
}

#[test]
fn a_match_with_somebody_the_table_does_not_know_is_not_guessed() {
    let told = guesses(&Hand::new().table(), &[played(with_top("Nobody"), 0)], 1);
    assert_eq!(told, [None]);
}

#[test]
fn half_right_is_told_as_chance_and_the_curve_goes_from_the_surest_to_the_least_sure() {
    let sure = |whole: f64| Guess {
        whole,
        lanes: [whole; 5],
    };
    let won = |side: usize| played(USUAL, side);
    // The surest guesses come true three times in four, the others half of the time.
    let mut all = Vec::new();
    for at in 0..200 {
        all.push((sure(4.0), won(usize::from(at % 4 == 0))));
        all.push((sure(0.5), won(at % 2)));
    }
    let all: Vec<(Guess, &Played)> = all.iter().map(|(guess, played)| (*guess, played)).collect();
    let proof = prove(&all, &all);
    assert!((proof.won.mean - 0.625).abs() < 1e-9 && proof.won.count == 400);
    assert_eq!((proof.curve.len(), proof.ahead[0].mean), (5, 1.0));
    assert!(proof.curve.windows(2).all(|two| two[0].said >= two[1].said));
    assert!(proof.curve[0].said > 0.65 && proof.curve[4].said < 0.6);
    let nobody = [(Guess::default(), all[0].1)];
    assert_eq!(prove(&all, &nobody).won.mean, 0.5);
}
