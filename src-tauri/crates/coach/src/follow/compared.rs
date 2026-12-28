//! What is held against what to tell whether the engine says too much.

use std::collections::BTreeMap;

use super::account::level;
use super::told::{spots, Spot, Told};
use crate::matches::Row;

/// The two sides of the comparison.
#[derive(Clone, Copy)]
pub struct Compared<'a> {
    /// Those the engine was asked about: what it says.
    pub asked: &'a [Told],
    /// Every one there is, for the matches won, as counting them asks nothing of the engine. None
    /// where those are the ones asked about that have a value.
    pub every: Option<&'a [Told]>,
    /// What the engine says of what was taken, in one decision.
    pub said: fn(&Told) -> Option<f64>,
}

impl<'a> Compared<'a> {
    /// Items. Its worth in one match cannot be held against that of another item in another match,
    /// where everything may be worth less: each is held against the usual one of its own decision.
    pub fn items(asked: &'a [Told], every: &'a [Told]) -> Compared<'a> {
        Compared {
            asked,
            every: Some(every),
            said: Told::over_usual,
        }
    }

    /// Runes and spells: the usual one is often not among those valued in a match.
    pub fn brought(asked: &'a [Told]) -> Compared<'a> {
        Compared {
            asked,
            every: None,
            said: Told::of_pick,
        }
    }

    /// Those the engine says something of, and those the matches won are counted in.
    pub(super) fn sides(&self) -> [Decisions<'a>; 2] {
        let valued = || {
            let asked = self.asked.iter();
            asked.filter(|one| (self.said)(one).is_some()).collect()
        };
        let asked = Decisions {
            all: valued(),
            places: spots(self.asked),
        };
        let every = Decisions {
            all: self.every.map_or_else(valued, |all| all.iter().collect()),
            places: spots(self.every.unwrap_or(self.asked)),
        };
        [asked, every]
    }
}

/// Decisions and a number for the place of each.
pub(super) struct Decisions<'a> {
    pub all: Vec<&'a Told>,
    places: BTreeMap<&'a Spot, u32>,
}

impl Decisions<'_> {
    /// `figures` and an outcome of each, less what the place and all that is held equal say of them.
    pub fn level<const N: usize>(
        &self,
        figures: impl Fn(&Told) -> Option<([f64; N], f64)>,
    ) -> Vec<Row<N>> {
        level(&self.all, false, figures, |one| self.places[&one.spot])
    }
}
