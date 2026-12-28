//! One decision with what the engine said of it: all that is counted from here on.

use std::collections::BTreeMap;

use advisor::Lane;

use super::equal::FIGURES;
use crate::matches::Class;

/// Where a decision was made: people are only held against others of the same one.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    pub champion: String,
    /// The place of the lane, from top to support.
    pub lane: usize,
    pub step: usize,
    pub class: Class,
}

impl Spot {
    pub fn new(champion: &str, lane: Lane, step: usize, class: Class) -> Spot {
        Spot {
            champion: champion.to_string(),
            lane: lane as usize,
            step,
            class,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Told {
    /// The match, by its place among all of them.
    pub game: u32,
    pub spot: Spot,
    pub tier: String,
    /// In the half that stays hidden.
    pub hidden: bool,
    /// What has to be the same before two people are held against each other.
    pub equal: [f64; FIGURES],
    pub won: bool,
    /// Gold over the lane opponent gained from the decision to 8 minutes after the item was done.
    /// None where the match was over by then.
    pub gold: Option<f64>,
    /// Kills and assists less deaths in that time. None where the question is not of a time.
    pub score: Option<f64>,
    /// What was made, what the engine goes for and what most people make.
    pub pick: u32,
    pub best: u32,
    pub usual: u32,
    /// How often what the engine goes for was made there by anyone.
    pub times: usize,
    /// Seconds a minute that going for each of a few is worth, those three among them.
    pub worth: Vec<(u32, f64)>,
}

impl Told {
    pub fn worth_of(&self, id: u32) -> Option<f64> {
        let found = self.worth.iter().find(|(other, _)| *other == id);
        found.map(|&(_, worth)| worth)
    }

    /// What the engine makes of what was taken.
    pub fn of_pick(&self) -> Option<f64> {
        self.worth_of(self.pick)
    }

    /// The same over what most people take in its place, in this very match.
    pub fn over_usual(&self) -> Option<f64> {
        Some(self.of_pick()? - self.worth_of(self.usual)?)
    }

    /// Whether the engine and most people go for different things and this one did as one of them
    /// says: with the engine, or not.
    pub fn sided(&self) -> Option<bool> {
        let parted = self.best != self.usual;
        let with = self.pick == self.best;
        (parted && (with || self.pick == self.usual)).then_some(with)
    }

    /// Seconds a minute left behind by making something else than what the engine goes for.
    pub fn lost(&self) -> Option<f64> {
        Some(self.worth_of(self.best)? - self.worth_of(self.pick)?)
    }

    /// The same as a part of what the best is worth.
    pub fn lost_share(&self) -> Option<f64> {
        let best = self.worth_of(self.best)?;
        (best > 0.0).then_some((self.lost()? / best).clamp(-1.0, 1.0))
    }
}

/// A number for each place, the same whatever part of `all` is looked at later.
pub fn spots(all: &[Told]) -> BTreeMap<&Spot, u32> {
    let mut out = BTreeMap::new();
    for one in all {
        let next = out.len() as u32;
        out.entry(&one.spot).or_insert(next);
    }
    out
}
