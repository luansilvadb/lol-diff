//! Which finished items may be the first ones of a build, for whoever knows that not all of them
//! may: an item that is good at the end of a build may be one that nobody begins with.

use super::shape::Shape;
use crate::catalog::{Catalog, Kind};

/// Items that stay for each of the first places, however many others look better on their own.
const PER_PLACE: usize = 5;

/// A place is free where nothing is listed for it, and where nothing that is can be had.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places {
    /// By place, from the first finished item of the match. The places after these are free.
    pub of: Vec<Vec<u32>>,
    /// Items that may take any of them.
    pub anywhere: Vec<u32>,
    /// Items that may be the next one, whatever its place: whoever asks takes a part in the bag to
    /// say so.
    pub begun: Vec<u32>,
}

impl Places {
    /// Whether `id` is one of those listed for `place`, counted from 0.
    pub fn lists(&self, place: usize, id: u32) -> bool {
        self.of
            .get(place)
            .is_some_and(|listed| listed.contains(&id))
    }

    /// Whether `id` may be the finished item at `place`. `fits` says what else could be had there.
    pub fn takes(&self, place: usize, id: u32, fits: impl Fn(u32) -> bool) -> bool {
        let mut others = self.of.get(place).into_iter().flatten();
        self.lists(place, id) || self.anywhere.contains(&id) || !others.any(|&other| fits(other))
    }
}

impl Shape {
    /// Whether each of the first finished items of `order` may be where it is, and every one goes
    /// with those before it, as do the boots. What every path begins with was settled before, and
    /// is not asked about.
    pub fn placed(&self, catalog: &Catalog, order: &[u32]) -> bool {
        let of = |kind: Kind| {
            let all = order.iter().enumerate();
            all.filter(move |(_, &id)| catalog.kind(id) == Some(kind))
        };
        let shod = of(Kind::Boots).all(|(at, &id)| {
            let before = order.get(..at).unwrap_or_default();
            at < self.lead.len() || self.wears(before, id)
        });
        let mut places = (self.taken..).zip(of(Kind::Finished));
        shod && places.all(|(place, (at, &id))| {
            let before = order.get(..at).unwrap_or_default();
            let fits = |other| {
                let there = self.items.contains(&other) && self.agrees(before, other);
                there && self.fits(catalog, before, other)
            };
            let begun = place == self.taken && self.places.begun.contains(&id);
            let may = || self.agrees(before, id) && self.places.takes(place, id, fits);
            at < self.lead.len() || begun || may()
        })
    }

    /// `items` and the best of those that may take each of the places still open: none of them may
    /// be among the best of all. `best` comes best first.
    pub fn with_openers(&self, best: &[u32], mut items: Vec<u32>) -> Vec<u32> {
        for place in self.taken..self.places.of.len() {
            let may = best.iter().filter(|&&id| self.places.lists(place, id));
            for &id in may.take(PER_PLACE) {
                if !items.contains(&id) {
                    items.push(id);
                }
            }
        }
        items
    }

    /// `order` with whatever may not be where it is put off until it may.
    pub fn arranged(&self, catalog: &Catalog, order: Vec<u32>) -> Vec<u32> {
        let (mut left, mut out) = (order, Vec::new());
        while let Some(at) = left.iter().position(|&id| self.allows(catalog, &out, id)) {
            out.push(left.remove(at));
        }
        out
    }
}
