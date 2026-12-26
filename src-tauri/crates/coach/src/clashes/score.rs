//! How good a guess is, and how far chance alone could have made it look so.

use std::collections::BTreeMap;

/// A mean over fights, with the doubt left by which matches happened to be looked at: fights of
/// one match go together.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Score {
    pub mean: f64,
    /// Half the width of the interval that holds the truth 19 times in 20.
    pub doubt: f64,
    pub count: usize,
}

/// Half the interval around a mean, from what each match pulls it by.
pub(crate) fn spread(pulls: impl Iterator<Item = f64>) -> f64 {
    let (sum, matches) = pulls.fold((0.0, 0.0), |(sum, n), pull| (sum + pull * pull, n + 1.0));
    // One match alone says nothing about chance.
    if matches > 1.0 {
        1.96 * (sum * matches / (matches - 1.0)).sqrt()
    } else {
        f64::INFINITY
    }
}

/// `all` is the match of each figure, and the figure.
pub(crate) fn mean(all: impl Iterator<Item = (u32, f64)>) -> Score {
    let mut games: BTreeMap<u32, (f64, usize)> = BTreeMap::new();
    for (game, figure) in all {
        let sum = games.entry(game).or_default();
        *sum = (sum.0 + figure, sum.1 + 1);
    }
    let count: usize = games.values().map(|game| game.1).sum();
    let total = count.max(1) as f64;
    let mean = games.values().map(|game| game.0).sum::<f64>() / total;
    let pulls = games
        .values()
        .map(|game| (game.0 - mean * game.1 as f64) / total);
    Score {
        mean,
        doubt: spread(pulls),
        count,
    }
}

/// Whether the guess was right; undecided is half right.
pub(super) fn right(said: f64, won: bool) -> f64 {
    if said == 0.5 {
        0.5
    } else {
        f64::from(u8::from((said > 0.5) == won))
    }
}

/// How surprised the guess was: 0.693 for whoever says one half to everything.
pub(super) fn loss(said: f64, won: bool) -> f64 {
    let given = if won { said } else { 1.0 - said };
    -given.max(1e-6).ln()
}

/// Fights to which a guess gave about the same chance, and how often it happened.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Bin {
    pub said: f64,
    pub happened: Score,
}

const BINS: usize = 10;

/// Each fight is looked at from the side the guess favours: the other one says the same thing.
pub fn calibration(all: &[(u32, f64, bool)]) -> Vec<Bin> {
    let favoured = all.iter().map(|&(game, said, won)| {
        let (said, won) = if said >= 0.5 {
            (said, won)
        } else {
            (1.0 - said, !won)
        };
        (game, said, f64::from(u8::from(won)))
    });
    let mut bins: Vec<Vec<(u32, f64, f64)>> = vec![Vec::new(); BINS];
    for one in favoured {
        let at = ((one.1 - 0.5) * 2.0 * BINS as f64) as usize;
        bins[at.min(BINS - 1)].push(one);
    }
    let filled = bins.into_iter().filter(|bin| !bin.is_empty());
    let told = filled.map(|bin| Bin {
        said: bin.iter().map(|one| one.1).sum::<f64>() / bin.len() as f64,
        happened: mean(bin.iter().map(|&(game, _, won)| (game, won))),
    });
    told.collect()
}
