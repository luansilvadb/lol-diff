//! What a finished run tells: the inventory at any minute, and what was bought and sold.

use super::{Bag, Timeline};
use crate::catalog::Catalog;
use crate::judge::Held;

impl Timeline {
    /// The inventory right after an `Opening::Now`.
    pub(crate) fn after_opening(&self) -> Option<&Bag> {
        self.states.get(1).map(|(_, bag)| bag)
    }

    pub(crate) fn sold_at_opening(&self) -> &[u32] {
        self.sold.get(..self.sold_at_opening).unwrap_or_default()
    }

    /// Everything held at `minute`, parts included.
    pub fn held_at(&self, catalog: &Catalog, minute: f64) -> Held {
        match self.states.get(self.state_at(minute)) {
            Some((_, bag)) => bag.held(catalog, self.lane, self.ranged, minute),
            None => Held::default(),
        }
    }

    /// What the run ends with.
    pub(crate) fn last_bag(&self) -> Option<&Bag> {
        self.states.last().map(|(_, bag)| bag)
    }

    /// Which inventory is in force at `minute`.
    pub(crate) fn state_at(&self, minute: f64) -> usize {
        self.states
            .iter()
            .rposition(|(from, _)| *from <= minute + 1e-9)
            .unwrap_or(0)
    }

    pub(crate) fn states(&self) -> usize {
        self.states.len()
    }

    /// Whether the inventory of a state reads differently from one minute to the next.
    pub(crate) fn grows(&self, catalog: &Catalog, state: usize) -> bool {
        self.states
            .get(state)
            .is_some_and(|(_, bag)| bag.grows(catalog, self.ranged))
    }

    /// Each target of the order with the minute it is ready, as far as the run went.
    pub fn completions(&self) -> &[(u32, f64)] {
        &self.completions
    }

    /// What was sold to make room.
    pub fn sold(&self) -> &[u32] {
        &self.sold
    }

    /// Gold left after the opening trip, or at the end of the run without one.
    pub fn gold_left(&self) -> f64 {
        self.gold_left
    }
}
