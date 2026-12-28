//! What a path has to be ahead by for how rare what is in it is. It tells which of two paths, never
//! whether one is worth buying: every share of a gain is a share of what the fights alone say.

use super::context::{Context, INCOMES};
use crate::margin::Handicap;
use crate::timeline::{Opening, Timeline};

impl Context<'_> {
    /// Share of the value from `minute` on.
    fn held_from(&self, minute: f64) -> f64 {
        let after = self.clock.points.iter().filter(|p| p.minute >= minute);
        after.map(|p| p.weight).sum()
    }

    /// The discount of `order`, each of its targets ready at the minute `ready` tells. Each counts
    /// for the share of the value in which it is held: the fights have nothing to prove of what the
    /// match does not get to.
    pub fn doubt_of(&self, order: &[u32], ready: impl Iterator<Item = (u32, f64)>) -> f64 {
        let costs = self.handicap.each(self.catalog, &self.player.owned, order);
        let cost = |id: u32| {
            let found = costs.iter().find(|one| one.0 == id);
            found.map_or(0.0, |one| one.1)
        };
        ready.map(|(id, at)| cost(id) * self.held_from(at)).sum()
    }

    /// `doubt_of` over the incomes the order is followed at.
    pub(super) fn doubted(&self, order: &[u32], timelines: &[Timeline; 3]) -> f64 {
        if self.handicap == Handicap::default() {
            return 0.0;
        }
        let each = timelines.iter().zip(INCOMES).map(|(timeline, (_, share))| {
            let ready = timeline.completions().iter().copied();
            share * self.doubt_of(order, ready)
        });
        each.sum()
    }

    /// `doubted` for an order that was not valued just now.
    pub fn doubt(&self, order: &[u32]) -> f64 {
        self.doubted(order, &self.paced(order, Opening::At(self.first_visit)))
    }

    /// What `order` brings over buying nothing by the fights alone, `value` being what it is chosen
    /// by.
    pub fn gain(&self, order: &[u32], value: f64, idle: f64) -> f64 {
        (value + self.doubt(order) - idle).max(0.0)
    }
}
