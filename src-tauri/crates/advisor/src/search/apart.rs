//! Which finished items do not go in the same build, for whoever knows that those who make one of
//! them leave the other out. `places` asks about one item at a time, and items that are each fine
//! where they are may still come from two builds that nobody mixes. Boots are asked about too, and
//! so is whatever else somebody chose that has a build of its own (`Request::going`).

use std::collections::BTreeSet;

use super::shape::Shape;
use crate::catalog::{Catalog, Kind};
use crate::request::Request;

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

impl Request {
    /// How many of the choices the build would go with (`going`, and the boots worn) are let go for
    /// want of candidates that go with them. Whoever cut the candidates down by anything else can
    /// tell by it that the cut went too far.
    pub fn lets_go(&self, catalog: &Catalog) -> usize {
        Shape::new(catalog, &self.player, self).let_go
    }
}

impl Shape {
    /// The same for a build that goes on from `held`, the finished items there are already, and
    /// from as much of `going` as leaves something for every place, what comes last being the
    /// first let go. Where nothing left goes with what is held it is not asked about: there is
    /// always something to buy.
    pub(super) fn after(mut self, held: Vec<u32>, going: &[u32]) -> Shape {
        let with = |chosen: usize| [held.as_slice(), going.get(..chosen).unwrap_or(going)].concat();
        let some = |with: &Vec<u32>| self.items.iter().any(|&id| self.apart.goes(id, with));
        let mut most = (1..=going.len()).rev();
        let chosen = most.find(|&chosen| self.fills(&with(chosen), &held));
        self.let_go = going.len() - chosen.unwrap_or(0);
        let Some(with) = chosen.map(with).or_else(|| Some(held).filter(some)) else {
            return self;
        };
        let (apart, begun) = (&self.apart, &self.places.begun);
        let stays = |id: &u32| apart.goes(*id, &with) || begun.contains(id);
        self.items.retain(stays);
        if self.boots.iter().any(stays) {
            self.boots.retain(stays);
        }
        self.with = with;
        self
    }

    /// Whether what goes with `with` is enough for a whole build, and for each of the first places,
    /// wherever what goes with `held` alone is.
    fn fills(&self, with: &[u32], held: &[u32]) -> bool {
        let count = |with: &[u32], place: Option<usize>| {
            let there = |id: u32| place.is_none_or(|place| self.places.lists(place, id));
            let going = |&&id: &&u32| there(id) && self.apart.goes(id, with);
            self.items.iter().filter(going).count()
        };
        let enough = |place: Option<usize>, needed: usize| {
            count(with, place) >= count(held, place).min(needed)
        };
        let mut open = self.taken..self.places.of.len();
        enough(None, self.item_slots) && open.all(|place| enough(Some(place), 1))
    }

    /// Whether `id` goes in a build with what is held and with all of `order`.
    pub fn agrees(&self, order: &[u32], id: u32) -> bool {
        self.apart.goes(id, &self.with) && self.apart.goes(id, order)
    }

    /// The same for a pair of boots. Where no pair does, any will do: nobody goes without.
    pub(super) fn wears(&self, order: &[u32], id: u32) -> bool {
        let begun = self.places.begun.contains(&id);
        let mut others = self.boots.iter();
        begun || self.agrees(order, id) || !others.any(|&other| self.agrees(order, other))
    }

    /// `order` without what whoever makes the rest of it leaves out, and with another pair of boots
    /// where they are what does not go. The first `settled` targets stay whatever they are.
    pub fn agreed(&self, catalog: &Catalog, order: &[u32], settled: usize) -> Vec<u32> {
        let mut out = Vec::new();
        for (at, &id) in order.iter().enumerate() {
            let pair = catalog.kind(id) == Some(Kind::Boots);
            if at < settled || self.agrees(&out, id) || pair && self.wears(&out, id) {
                out.push(id);
            } else if pair {
                let mut others = self.boots.iter().copied();
                out.extend(others.find(|&other| self.agrees(&out, other)));
            }
        }
        out
    }
}
