//! What each figure of a fight weighs in who wins it, with the doubt left by which matches happened
//! to be looked at.

use std::collections::BTreeMap;

use super::fit::{chance, curve, fit, score, solve};
use super::score::{spread, Score};

/// The weight of each figure, all of them side by side. The fights of one match go together: if they
/// were counted as so many proofs, the doubt would come out too small.
pub(super) fn weigh<const N: usize>(
    all: impl Iterator<Item = (u32, [f64; N], bool)>,
) -> [Score; N] {
    let all: Vec<(u32, [f64; N], bool)> = all.collect();
    let rows: Vec<([f64; N], bool)> = all.iter().map(|&(_, f, won)| (f, won)).collect();
    let weights = fit(&rows);
    let bend = curve(&weights, &rows);
    // How each match pulls at the weights.
    let mut games: BTreeMap<u32, [f64; N]> = BTreeMap::new();
    for (game, figures, won) in &all {
        let off = f64::from(u8::from(*won)) - chance(score(&weights, figures));
        let pull = games.entry(*game).or_insert([0.0; N]);
        for (pull, figure) in pull.iter_mut().zip(figures) {
            *pull += off * figure;
        }
    }
    std::array::from_fn(|at| {
        let one = solve(bend, std::array::from_fn(|n| f64::from(u8::from(n == at))));
        Score {
            mean: weights[at],
            doubt: spread(games.values().map(|pull| score(&one, pull))),
            count: all.len(),
        }
    })
}

/// How two figures go together, -1 to 1. Both sides of a fight are alike, so the usual one is 0.
pub(super) fn together(one: &[f64], other: &[f64]) -> f64 {
    let of = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let size = (of(one, one) * of(other, other)).sqrt();
    if size > 0.0 {
        of(one, other) / size
    } else {
        0.0
    }
}
