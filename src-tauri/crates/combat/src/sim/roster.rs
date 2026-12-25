use std::ops::Range;

use super::constants::MAX_UNITS;
use super::state::State;
use crate::model::memory::Memory;
use crate::model::unit::Unit;

/// Both teams, which do not change during the fight. The fighters of side A come first.
pub(crate) struct Roster {
    pub units: Vec<Unit>,
    pub split: usize,
}

/// Everything that does change.
pub(crate) struct Board {
    pub state: [State; MAX_UNITS],
    pub memory: Vec<Memory>,
}

impl Roster {
    pub fn side(&self, i: usize) -> usize {
        usize::from(i >= self.split)
    }

    pub fn team(&self, side: usize) -> Range<usize> {
        if side == 0 {
            0..self.split
        } else {
            self.split..self.units.len()
        }
    }

    pub fn foes(&self, i: usize) -> Range<usize> {
        self.team(1 - self.side(i))
    }

    /// Index of a fighter inside its own team.
    pub fn local(&self, i: usize) -> usize {
        i - self.team(self.side(i)).start
    }
}
