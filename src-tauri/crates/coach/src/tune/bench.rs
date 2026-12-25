//! Tries sets of knobs on some of the matches, and tells a real difference from chance.

use std::cell::RefCell;
use std::collections::HashMap;

use super::space::Range;
use super::Loss;
use crate::parallel;

/// What moving one knob over its whole range has to win, as a share of the error of guessing the
/// same for everyone. Facts that do not care leave every knob where it was.
const PULL: f64 = 0.01;

/// A set of knobs and its error in each match of the bench.
#[derive(Clone, Debug)]
pub(super) struct Tried {
    /// By knob, from 0 to 1 over its range.
    pub places: Vec<f64>,
    pub losses: Vec<f64>,
}

/// Errors already worked out, by match and by the bits of the places. Searches over parts of the
/// same matches ask much the same questions, and a match takes a hundred fights to answer one.
pub(super) type Known = RefCell<HashMap<(usize, Vec<u64>), f64>>;

pub(super) struct Bench<'a> {
    pub ranges: &'a [Range],
    pub loss: &'a Loss<'a>,
    pub known: &'a Known,
    pub games: Vec<usize>,
    pub threads: usize,
}

pub(super) fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

/// Mean and standard deviation of how much more `other` misses by than `one`, match by match:
/// what makes a match hard is the same for both and drops out.
pub(super) fn apart(one: &[f64], other: &[f64]) -> (f64, f64) {
    let more: Vec<f64> = one.iter().zip(other).map(|(a, b)| b - a).collect();
    let mean = mean(&more);
    let squares: f64 = more.iter().map(|m| (m - mean).powi(2)).sum();
    // One match alone says nothing about chance.
    let deviation = if more.len() > 1 {
        (squares / (more.len() - 1) as f64).sqrt()
    } else {
        f64::INFINITY
    };
    (mean, deviation)
}

/// Whether `other` misses by more than `one` beyond this many standard errors.
pub(super) fn worse_by(errors: f64, one: &[f64], other: &[f64]) -> bool {
    let (mean, deviation) = apart(one, other);
    mean > 1e-9 && mean > errors * deviation / (one.len() as f64).sqrt()
}

/// The same beyond what chance usually explains: two standard errors.
pub(super) fn worse(one: &[f64], other: &[f64]) -> bool {
    worse_by(2.0, one, other)
}

pub(super) fn values(ranges: &[Range], places: &[f64]) -> Vec<f64> {
    let pairs = ranges.iter().zip(places);
    pairs.map(|(range, place)| range.value(*place)).collect()
}

impl Bench<'_> {
    pub fn start(&self) -> Vec<f64> {
        self.ranges.iter().map(|r| r.place(r.start)).collect()
    }

    pub fn try_all(&self, sets: Vec<Vec<f64>>) -> Vec<Tried> {
        let key = |game: usize, places: &[f64]| {
            let bits = places.iter().map(|place| place.to_bits());
            (game, bits.collect::<Vec<u64>>())
        };
        let mut known = self.known.borrow_mut();
        let all = sets.iter().flat_map(|places| {
            let games = self.games.iter();
            games.map(move |&game| (key(game, places), places))
        });
        let new: Vec<_> = all.filter(|(key, _)| !known.contains_key(key)).collect();
        let (ranges, loss) = (self.ranges, self.loss);
        let losses = parallel::map(self.threads, &new, |((game, _), places)| {
            loss(*game, &values(ranges, places))
        });
        known.extend(new.into_iter().map(|(key, _)| key).zip(losses));
        let losses = |places: &[f64]| {
            let games = self.games.iter();
            games.map(|&game| known[&key(game, places)]).collect()
        };
        let tried = sets.into_iter().map(|places| Tried {
            losses: losses(&places),
            places,
        });
        tried.collect()
    }

    /// The error, and a little more for every step away from where the model is.
    pub fn cost(&self, tried: &Tried) -> f64 {
        let start = self.start();
        let steps = tried.places.iter().zip(start).map(|(p, s)| (p - s).abs());
        mean(&tried.losses) + PULL * steps.sum::<f64>()
    }
}
