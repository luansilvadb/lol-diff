//! Whether those who did as the engine says did better than those who did as most people do, where
//! the two disagree and everything else that is known is equal.

use std::collections::BTreeSet;

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use super::equal::equal;
use super::told::{spots, Spot, Told};
use crate::clashes::Score;
use crate::matches::{levelled, regress, Row};

/// A figure and half the width of its interval, for whoever only reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Figure {
    pub mean: f64,
    pub margin: f64,
    pub matches: usize,
    /// Whether there was enough to tell anything. Where not, the margin is as wide as they come.
    pub known: bool,
}

/// Without its figures where nothing was measured: a zero there would read as one that was found.
impl Serialize for Figure {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let mut out = to.serialize_struct("Figure", 4)?;
        if self.known {
            out.serialize_field("mean", &self.mean)?;
            out.serialize_field("margin", &self.margin)?;
        }
        out.serialize_field("matches", &self.matches)?;
        out.serialize_field("known", &self.known)?;
        out.end()
    }
}

/// Nothing is known: as far off as a figure in a hundred can be.
const UNKNOWN: f64 = 100.0;
/// With fewer matches than this on either side the interval itself is not to be trusted: with one it
/// comes out as nothing at all.
pub(super) const LEAST: usize = 30;

pub(super) fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

impl Figure {
    /// What a point of the only figure of `rows` adds to the outcome.
    pub(super) fn of(rows: &[Row<1>]) -> Figure {
        let [score] = regress(rows);
        Figure::told(score, rows.iter().map(|row| row.game))
    }

    pub(super) fn told(score: Score, games: impl Iterator<Item = u32>) -> Figure {
        let known = score.count > 0 && score.doubt.is_finite();
        Figure {
            mean: if known { round(score.mean) } else { 0.0 },
            margin: if known { round(score.doubt) } else { UNKNOWN },
            matches: games.collect::<BTreeSet<u32>>().len(),
            known,
        }
    }

    /// `fewest` is how many there are on the smaller side.
    pub(super) fn trusted(self, fewest: usize) -> Figure {
        if fewest >= LEAST {
            return self;
        }
        Figure {
            mean: 0.0,
            margin: UNKNOWN,
            known: false,
            ..self
        }
    }

    /// More than chance alone would give, whichever way.
    pub fn sure(&self) -> bool {
        self.known && self.mean.abs() > self.margin
    }
}

/// What following the engine brought over following the majority.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Account {
    /// Matches won more in a hundred. This is what counts.
    pub wins: Figure,
    /// Gold over the lane opponent gained until 8 minutes after the item, and kills and assists less
    /// deaths in that time: what one person did, whoever carried the match.
    pub gold: Figure,
    pub score: Figure,
}

impl Account {
    /// Whether what one person did says the opposite of who won, both beyond doubt.
    pub fn at_odds(&self) -> bool {
        let against = |one: &Figure| one.sure() && one.mean * self.wins.mean < 0.0;
        self.wins.sure() && (against(&self.gold) || against(&self.score))
    }
}

/// `N` figures and an outcome of each decision, less what the place and all that is held equal
/// already say of them. A decision without them is left out.
pub(super) fn level<const N: usize>(
    all: &[&Told],
    common: bool,
    figures: impl Fn(&Told) -> Option<([f64; N], f64)>,
    group: impl Fn(&Told) -> u32,
) -> Vec<Row<N>> {
    let (mut kept, mut rows) = (Vec::new(), Vec::new());
    for &one in all {
        let Some((figures, won)) = figures(one) else {
            continue;
        };
        kept.push(one);
        rows.push(Row {
            game: one.game,
            group: group(one),
            figures,
            won,
        });
    }
    levelled(&rows, &equal(&kept, common))
}

/// The decisions in which the two disagree, ready to be told by any group of places.
pub struct Sided<'t> {
    places: Vec<&'t Spot>,
    /// By place, how many went against the engine and with it.
    sides: Vec<[usize; 2]>,
    wins: Vec<Row<1>>,
    gold: Vec<Row<1>>,
    score: Vec<Row<1>>,
}

impl<'t> Sided<'t> {
    pub fn new(all: &'t [Told], keep: impl Fn(&Told) -> bool) -> Sided<'t> {
        let numbers = spots(all);
        let kept: Vec<&Told> = all.iter().filter(|one| keep(one)).collect();
        let rows = |outcome: &dyn Fn(&Told) -> Option<f64>| {
            let figures = |one: &Told| Some(([f64::from(u8::from(one.sided()?))], outcome(one)?));
            level(&kept, false, figures, |one| numbers[&one.spot])
        };
        let mut places: Vec<(u32, &Spot)> = numbers.iter().map(|(&spot, &n)| (n, spot)).collect();
        places.sort_unstable();
        let mut sides = vec![[0; 2]; places.len()];
        for one in &kept {
            if let Some(with) = one.sided() {
                sides[numbers[&one.spot] as usize][usize::from(with)] += 1;
            }
        }
        Sided {
            sides,
            wins: rows(&|one| Some(100.0 * f64::from(u8::from(one.won)))),
            gold: rows(&|one| one.gold),
            score: rows(&|one| one.score),
            places: places.into_iter().map(|(_, spot)| spot).collect(),
        }
    }

    /// People on the smaller side, in the places that have both.
    fn fewest(&self, keep: impl Fn(&Spot) -> bool) -> usize {
        let there = self.places.iter().zip(&self.sides);
        let there = there.filter(|(spot, sides)| keep(spot) && !sides.contains(&0));
        let sum = there.fold([0; 2], |sum, (_, [no, yes])| [sum[0] + no, sum[1] + yes]);
        sum[0].min(sum[1])
    }

    /// What comes of the places that `keep` lets through.
    pub fn account(&self, keep: impl Fn(&Spot) -> bool) -> Account {
        let fewest = self.fewest(&keep);
        let of = |rows: &[Row<1>]| {
            let rows = rows.iter();
            let rows = rows.filter(|row| keep(self.places[row.group as usize]));
            Figure::of(&rows.copied().collect::<Vec<_>>()).trusted(fewest)
        };
        Account {
            wins: of(&self.wins),
            gold: of(&self.gold),
            score: of(&self.score),
        }
    }
}
