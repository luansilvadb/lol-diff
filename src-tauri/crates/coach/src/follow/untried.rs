//! What the engine tells people to make and next to nobody made: neither a win nor a loss, but builds
//! that no match can say anything of yet.

use std::collections::BTreeMap;

use serde::Serialize;

use super::made::UNTRIED;
use super::told::{Spot, Told};

/// Something the engine goes for that was hardly ever made by that champion at that step.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Unheard {
    pub champion: String,
    pub step: usize,
    pub id: u32,
    /// Decisions in which the engine goes for it, and times anyone made it there.
    pub told: usize,
    pub made: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Unproven {
    /// Decisions looked at, and those in which nobody makes what the engine goes for.
    pub asked: usize,
    pub untried: usize,
    /// Whether what it goes for most at one of the steps is something nobody makes.
    pub first: bool,
}

impl Unproven {
    /// Whether the engine tells too much that nobody did for anything to be proven.
    pub fn is(&self) -> bool {
        self.first || 2 * self.untried > self.asked
    }
}

/// Of the places that `keep` lets through.
pub fn unproven(all: &[Told], keep: impl Fn(&Spot) -> bool) -> Unproven {
    let mut steps: BTreeMap<usize, BTreeMap<u32, (usize, usize)>> = BTreeMap::new();
    let mut out = Unproven::default();
    for one in all.iter().filter(|one| keep(&one.spot)) {
        out.asked += 1;
        out.untried += usize::from(one.times < UNTRIED);
        let told = steps.entry(one.spot.step).or_default();
        told.entry(one.best).or_insert((0, one.times)).0 += 1;
    }
    let most = |told: &BTreeMap<u32, (usize, usize)>| {
        let most = told.values().max_by_key(|(count, _)| *count);
        most.is_some_and(|(_, times)| *times < UNTRIED)
    };
    out.first = steps.values().any(most);
    out
}

/// All of them, the ones told most often first.
pub fn unheard(all: &[Told]) -> Vec<Unheard> {
    let mut found: BTreeMap<(&str, usize, u32), (usize, usize)> = BTreeMap::new();
    for one in all.iter().filter(|one| one.times < UNTRIED) {
        let key = (one.spot.champion.as_str(), one.spot.step, one.best);
        found.entry(key).or_insert((0, one.times)).0 += 1;
    }
    let one =
        |((champion, step, id), (told, made)): ((&str, usize, u32), (usize, usize))| Unheard {
            champion: champion.to_string(),
            step,
            id,
            told,
            made,
        };
    let mut out: Vec<Unheard> = found.into_iter().map(one).collect();
    out.sort_by_key(|one| std::cmp::Reverse(one.told));
    out
}
