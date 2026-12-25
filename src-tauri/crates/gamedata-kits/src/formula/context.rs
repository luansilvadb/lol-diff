//! Where the names of a formula are looked up: the spell, then the other records of its ability.

use gamedata::kit::Formula;

use super::algebra;
use crate::game::{Records, Spell};

/// Formulas may build on one another; a loop must not run forever.
pub const DEEPEST: u8 = 8;

#[derive(Clone, Copy, Debug)]
pub struct Context<'a> {
    pub records: Records<'a>,
    /// The spell the value belongs to, then its ability's other records.
    pub family: &'a [Spell<'a>],
    pub ranks: u8,
}

impl<'a> Context<'a> {
    /// The list from rank 1 to the last rank; `raw` starts at rank 0.
    pub fn ranked(&self, raw: &[f64]) -> Formula {
        let last = raw.last().copied().unwrap_or(0.0);
        let values = (1..=usize::from(self.ranks.max(1))).map(|rank| raw.get(rank).copied().unwrap_or(last));
        algebra::per_rank(values.collect())
    }

    pub fn data(&self, name: &str) -> Option<Formula> {
        let found = self.family.iter().find_map(|spell| spell.data(name));
        found.map(|raw| self.ranked(&raw))
    }

    pub fn effect(&self, n: usize) -> Option<Formula> {
        let found = self.family.first().and_then(|spell| spell.effect(n));
        found.map(|raw| self.ranked(&raw))
    }
}
