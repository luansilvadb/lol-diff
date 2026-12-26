//! Whether the value of a bag tells anything of matches it was not fitted to, and whether it tells
//! more as the engine counts it than as the simulator says it.

use serde::Serialize;

use super::regress::{dot, weights, Row};
use crate::clashes::{mean, Score};

/// Part of all there is to know about who wins, in millionths. Below 0, it was noise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Foretold {
    /// As the simulator says it, as the engine counts it, and how much more that is.
    pub said: Score,
    pub counted: Score,
    pub more: Score,
}

/// How many points a second gives is fitted on `fit`, for each of the two values of a row, and
/// tried on `hidden`. Both are `levelled`.
pub fn foretell(fit: &[Row<2>], hidden: &[Row<2>]) -> Foretold {
    let only = |at: usize| {
        let alone = fit.iter().map(|row| {
            let mut row = *row;
            row.figures[1 - at] = 0.0;
            row
        });
        weights(&alone.collect::<Vec<_>>()).0
    };
    let (said, counted) = (only(0), only(1));
    let all: f64 = hidden.iter().map(|row| row.won * row.won).sum();
    let scale = 1e6 * hidden.len() as f64 / all.max(f64::MIN_POSITIVE);
    let off = |row: &Row<2>, weights: &[f64; 2]| (row.won - dot(weights, &row.figures)).powi(2);
    let gain = |less: [f64; 2], more: [f64; 2]| {
        let all = hidden.iter();
        mean(all.map(|row| (row.game, (off(row, &less) - off(row, &more)) * scale)))
    };
    Foretold {
        said: gain([0.0; 2], said),
        counted: gain([0.0; 2], counted),
        more: gain(said, counted),
    }
}
