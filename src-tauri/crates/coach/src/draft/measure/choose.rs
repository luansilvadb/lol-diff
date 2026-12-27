//! How to count: how fast a match gets old and how many it takes to believe a champion is unusual.
//! Nothing here is an opinion. Tables are made as they would have been at many a patch, and what
//! foretells the patches that came next best is what is used.

use super::field::Field;
use super::gold::LaneGold;
use super::wins::{side, wins};
use crate::parallel;

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    /// In so many patches a match comes to weigh half as much.
    pub half_life: f64,
    /// Matches that say nothing each champion starts with: for what it wins, and for its gold.
    pub wins: f64,
    pub gold: f64,
    /// The same for each two who meet, by lane.
    pub pairs: [f64; 5],
}

const HALF_LIVES: [f64; 5] = [3.0, 6.0, 12.0, 24.0, 48.0];
const WINS: [f64; 5] = [400.0, 800.0, 1200.0, 1600.0, 2400.0];
const GOLD: [f64; 5] = [5.0, 10.0, 20.0, 40.0, 80.0];
const PAIRS: [f64; 6] = [15.0, 30.0, 60.0, 120.0, 250.0, 500.0];

/// Patches a table is asked about after the last one it was made from. A table is in use for a
/// few of them, and further away it is the champions that change, not how to count.
const NEXT: f64 = 3.0;

/// The matches of a table made at some patch, by weight, and the ones it is judged by.
struct Then {
    weights: Vec<f64>,
    next: Vec<usize>,
}

/// A table every second patch, once a third of them have gone by.
fn made(field: &Field, half_life: f64) -> Vec<Then> {
    let count = field.patches.len();
    let ages = (1..count - count / 3).rev().step_by(2);
    let then = ages.map(|age| {
        let newest = age as f64;
        let next = field.seen.iter().enumerate();
        let next = next.filter(|(_, one)| one.age < newest && one.age >= newest - NEXT);
        Then {
            weights: field.weights(half_life, newest),
            next: next.map(|(at, _)| at).collect(),
        }
    });
    then.collect()
}

/// The best of several by the error each one made.
fn least<T: Copy>(all: &[T], errors: &[f64]) -> T {
    let mut best = 0;
    for (at, error) in errors.iter().enumerate() {
        if *error < errors[best] {
            best = at;
        }
    }
    all[best]
}

fn error_of_wins(field: &Field, then: &Then, pull: f64) -> f64 {
    let usual = side(field, &then.weights);
    let none = std::array::from_fn(|_| None);
    let worth = wins(field, &then.weights, &none, pull).solved.worth;
    let next = then.next.iter().map(|&at| {
        let one = &field.seen[at];
        let [mine, theirs] = one.seats.map(|side| side.map(|pick| worth[pick]));
        let said = mine.iter().sum::<f64>() - theirs.iter().sum::<f64>();
        (one.won - usual - said).powi(2)
    });
    next.sum()
}

/// The error of each of `PAIRS` in a lane, after the one of leaving the pairs out.
fn errors_of_gold(field: &Field, then: &Then, lane: usize, pull: f64) -> Vec<f64> {
    let gold = LaneGold::new(field, &then.weights, lane, pull);
    let mut errors = vec![0.0; 1 + PAIRS.len()];
    for one in then.next.iter().map(|&at| &field.seen[at]) {
        let Some(had) = one.gold.map(|gold| gold[lane]) else {
            continue;
        };
        let two = one.seats.map(|side| side[lane]);
        let [mine, theirs] = two.map(|pick| gold.own.worth[pick]);
        let left = had - (mine - theirs);
        errors[0] += left * left;
        for (error, pull) in errors.iter_mut().skip(1).zip(PAIRS) {
            *error += (left - gold.left_over(two, pull)).powi(2);
        }
    }
    errors
}

fn summed(all: impl IntoIterator<Item = Vec<f64>>) -> Vec<f64> {
    let nothing = vec![0.0; 1 + PAIRS.len()];
    let add = |sum: Vec<f64>, one: Vec<f64>| sum.iter().zip(one).map(|(a, b)| a + b).collect();
    all.into_iter().fold(nothing, add)
}

pub(super) fn choose(field: &Field, threads: usize) -> Choice {
    let lives = HALF_LIVES.into_iter();
    let settings: Vec<(f64, f64)> = lives
        .flat_map(|life| WINS.map(|pull| (life, pull)))
        .collect();
    let errors = parallel::map(threads, &settings, |&(life, pull)| {
        let made = made(field, life);
        made.iter()
            .map(|then| error_of_wins(field, then, pull))
            .sum()
    });
    let (half_life, wins) = least(&settings, &errors);
    let made = made(field, half_life);
    let lanes: Vec<usize> = (0..5).collect();
    let of = |pull: f64| {
        parallel::map(threads, &lanes, |&lane| {
            summed(
                made.iter()
                    .map(|then| errors_of_gold(field, then, lane, pull)),
            )
        })
    };
    let alone = |pull| of(pull).iter().map(|errors| errors[0]).sum();
    let gold = least(&GOLD, &GOLD.map(alone));
    let pairs = of(gold);
    Choice {
        half_life,
        wins,
        gold,
        pairs: std::array::from_fn(|lane| least(&PAIRS, &pairs[lane][1..])),
    }
}
