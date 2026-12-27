//! The rule that tells whether real matches bear a list out, on lists whose truth the test decided.

mod common;

use std::collections::BTreeMap;

use coach::draft::measure::Played;
use coach::draft::Measured;
use coach::force::{check, proven, real, Force, OfLane, Own, Real, Verdict};
use common::drawn::{matches, no_pair, no_team, Dice, World};
use common::strengths::damage;

const CHAMPIONS: usize = 40;
/// Half the interval of a champion met in some 3,000 matches.
const MARGIN: f64 = 1.8;

/// From -1 to 1.
fn any(dice: &mut Dice) -> f64 {
    2.0 * dice.share() - 1.0
}

/// What each champion really wins, as matches tell it.
fn won(dice: &mut Dice) -> Vec<(f64, f64)> {
    let one = |_| {
        let truth = 4.0 * any(dice);
        (truth, truth + MARGIN * any(dice))
    };
    (0..CHAMPIONS).map(one).collect()
}

fn verdict(said: &[f64], won: &[(f64, f64)]) -> Verdict {
    let mut champions = BTreeMap::new();
    let mut met = BTreeMap::new();
    for (at, (&mean, &(_, worth))) in said.iter().zip(won).enumerate() {
        let own = Own {
            mean,
            ..Own::default()
        };
        champions.insert(format!("C{at}"), own);
        let told = Measured {
            worth,
            margin: MARGIN,
        };
        met.insert(format!("C{at}"), told);
    }
    let lane = OfLane {
        proven: false,
        champions,
    };
    let force = Force {
        lanes: BTreeMap::from([("top".to_string(), lane)]),
        ..Force::default()
    };
    check(&force, &Real::from([("top".to_string(), met)]))["top"]
}

#[test]
fn a_right_list_is_borne_out_and_the_same_one_upside_down_is_not() {
    let mut dice = Dice::new(5);
    let won = won(&mut dice);
    // In another unit, and not exact either.
    let right: Vec<f64> = won
        .iter()
        .map(|(truth, _)| 3.0 * truth + 4.0 * any(&mut dice))
        .collect();
    let found = verdict(&right, &won);
    assert!(found.proven(), "{found:?}");
    assert!(
        found.together.worth > 0.8 && found.reliable > 0.7,
        "{found:?}"
    );
    assert!(
        found.top.worth > 1.0 && found.bottom.worth < -1.0,
        "{found:?}"
    );
    let turned: Vec<f64> = right.iter().map(|said| -said).collect();
    assert!(!verdict(&turned, &won).proven());
}

#[test]
fn a_drawn_list_is_hardly_ever_borne_out() {
    let mut dice = Dice::new(9);
    let won = won(&mut dice);
    let drawn = |_: &usize| {
        let said: Vec<f64> = (0..CHAMPIONS).map(|_| any(&mut dice)).collect();
        verdict(&said, &won).proven()
    };
    let borne = (0..60).filter(drawn).count();
    assert!(borne <= 3, "{borne} of 60");
}

#[test]
fn a_list_that_tells_nobody_apart_is_not_borne_out() {
    let won = won(&mut Dice::new(2));
    assert!(!verdict(&[0.0; CHAMPIONS], &won).proven());
}

/// `T0` wins 6 more in 100 than the other five.
fn strong(champion: &str, _: usize) -> [f64; 2] {
    [if champion == "T0" { 6.0 } else { 0.0 }, 0.0]
}

#[test]
fn what_is_real_comes_out_of_the_matches_as_it_is() {
    let world = World {
        own: strong,
        pair: no_pair,
        team: no_team,
    };
    let played = matches(&world, 12_000, 5);
    let real = real(&played.iter().collect::<Vec<&Played>>(), &damage);
    assert_eq!(
        real.keys().collect::<Vec<_>>(),
        ["bottom", "jungle", "middle", "support", "top"]
    );
    let first = real["top"]["T0"];
    // One pick in six is that good, and the usual pick has its part of it. Nothing is pulled.
    assert!((first.worth - 5.0).abs() < 1.5 * first.margin, "{first:?}");
    assert!(first.is_proven());
}

#[test]
fn a_lane_nobody_looked_at_is_not_proven() {
    let lane = OfLane {
        proven: true,
        champions: BTreeMap::new(),
    };
    let force = Force {
        lanes: BTreeMap::from([("top".to_string(), lane)]),
        ..Force::default()
    };
    assert!(check(&force, &Real::new()).is_empty());
    assert!(!proven(force, &BTreeMap::new()).lanes["top"].proven);
}
