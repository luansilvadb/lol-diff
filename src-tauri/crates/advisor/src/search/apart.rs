//! Which finished items do not go in the same build, for whoever knows that those who make one of
//! them leave the other out. `places` asks about one item at a time, and items that are each fine
//! where they are may still come from two builds that nobody mixes.

use std::collections::BTreeSet;

use super::shape::Shape;

/// Pairs that nobody builds together, the lower id first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Apart(pub BTreeSet<(u32, u32)>);

impl Apart {
    /// Whether `id` goes in a build with each of `others`.
    pub fn goes(&self, id: u32, others: &[u32]) -> bool {
        let pair = |other: u32| (id.min(other), id.max(other));
        !others.iter().any(|&other| self.0.contains(&pair(other)))
    }
}

impl Shape {
    /// The same for a build that goes on from `held`, the finished items there are already. Where
    /// nothing left goes with them they are not asked about: there is always something to buy.
    pub(super) fn after(mut self, held: Vec<u32>) -> Shape {
        let goes = |id: u32| self.apart.goes(id, &held);
        let going: Vec<u32> = self.items.iter().copied().filter(|&id| goes(id)).collect();
        if going.is_empty() {
            return self;
        }
        let begun = &self.places.begun;
        self.items
            .retain(|id| going.contains(id) || begun.contains(id));
        self.with = held;
        self
    }

    /// Whether `id` goes in a build with what is held and with all of `order`.
    pub fn agrees(&self, order: &[u32], id: u32) -> bool {
        self.apart.goes(id, &self.with) && self.apart.goes(id, order)
    }

    /// `order` without what whoever makes the rest of it leaves out. The first `settled` targets
    /// stay whatever they are.
    pub fn agreed(&self, order: &[u32], settled: usize) -> Vec<u32> {
        let mut out = Vec::new();
        for (at, &id) in order.iter().enumerate() {
            if at < settled || self.agrees(&out, id) {
                out.push(id);
            }
        }
        out
    }
}
