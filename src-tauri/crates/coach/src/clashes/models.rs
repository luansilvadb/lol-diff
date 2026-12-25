//! The guesses that are held against each other, each fitted to other matches than the ones it is
//! judged on.

use super::bout::Bout;
use super::fit::{chance, fit, score};
use super::groups::size;

/// Parts the matches are dealt into; each is judged by what the others taught.
pub const FOLDS: u32 = 5;

/// What makes a guess.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    /// Whoever has more gold there. It says who, not how surely.
    Gold,
    /// The margin of the simulator, through a curve of one parameter.
    Simulator,
    /// Gold, levels and numbers, weighed for each size of fight apart.
    Known,
    /// The same and the margin.
    Both,
}

/// The chance each guess gives side 0 of losing fewer, for one fight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Judged {
    pub gold: f64,
    pub simulator: f64,
    pub known: f64,
    pub both: f64,
}

impl Judged {
    pub fn of(&self, model: Model) -> f64 {
        match model {
            Model::Gold => self.gold,
            Model::Simulator => self.simulator,
            Model::Known => self.known,
            Model::Both => self.both,
        }
    }
}

/// Gold, gold as it matters later in the match, levels and numbers, side 0 over side 1. As parts
/// of the whole: a thousand gold is a lot at minute 5 and little at minute 30.
pub(super) fn figures(bout: &Bout) -> [f64; 4] {
    let ratio = |of: [f64; 2]| (of[0].max(1.0) / of[1].max(1.0)).ln();
    let people = [0, 1].map(|side: usize| bout.people[side].len() as f64);
    let gold = ratio(bout.gold);
    [
        gold,
        gold * bout.minute / 20.0,
        ratio(bout.levels),
        ratio(people),
    ]
}

/// Seconds of a health bar: the margin is counted in bars.
const BAR: f64 = 10.0;

/// Bars for each pair of people who can meet. The margin adds up over the team, so five against
/// five have five times as much to win as a duel, and are no surer for it.
fn margin(bout: &Bout) -> f64 {
    let fewest = bout.people[0].len().min(bout.people[1].len());
    bout.margin / BAR / fewest.max(1) as f64
}

/// The figures and what the simulator says, as a chance: a margin twice as wide is not a fight
/// twice as sure.
fn with_said(bout: &Bout, curve: &[f64; 1]) -> [f64; 5] {
    let [a, b, c, d] = figures(bout);
    [a, b, c, d, chance(score(curve, &[margin(bout)])) - 0.5]
}

/// Which part a match is in. The same match always falls in the same one.
pub(super) fn fold(game: u32) -> u32 {
    game.wrapping_mul(0x9E37_79B1) >> 16 & 0xFFFF
}

/// What every guess says of every fight, from what the matches of the other parts taught it.
pub fn models(bouts: &[Bout]) -> Vec<Judged> {
    let mut out = vec![Judged::default(); bouts.len()];
    let here = |bout: &Bout, part: u32| fold(bout.game) % FOLDS == part;
    for part in 0..FOLDS {
        let taught = || bouts.iter().filter(|bout| !here(bout, part));
        let margins: Vec<_> = taught().map(|b| ([margin(b)], b.won())).collect();
        let curve = fit(&margins);
        let sizes = 0..super::groups::SIZES.len();
        let weights: Vec<_> = sizes
            .map(|one| {
                let same = || taught().filter(|bout| size(bout) == one);
                let known: Vec<_> = same().map(|b| (figures(b), b.won())).collect();
                let both: Vec<_> = same().map(|b| (with_said(b, &curve), b.won())).collect();
                (fit(&known), fit(&both))
            })
            .collect();
        for (bout, out) in bouts.iter().zip(&mut out).filter(|(b, _)| here(b, part)) {
            let (known, both) = &weights[size(bout)];
            *out = Judged {
                gold: match bout.gold[0].total_cmp(&bout.gold[1]) {
                    std::cmp::Ordering::Less => 0.0,
                    std::cmp::Ordering::Equal => 0.5,
                    std::cmp::Ordering::Greater => 1.0,
                },
                simulator: chance(score(&curve, &[margin(bout)])),
                known: chance(score(known, &figures(bout))),
                both: chance(score(both, &with_said(bout, &curve))),
            };
        }
    }
    out
}
