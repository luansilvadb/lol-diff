//! What a choice has to prove for being rare. The fights are the proof and how often players make
//! each choice is what is believed before them: the rarer one has to be ahead by more.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalog::{Catalog, Kind};
use crate::timeline::Owned;

/// Seconds of fighting a minute the simulator may be wrong by, where exactly one of a kind is
/// taken: the rune page, the order of the abilities, the spells and the starting item.
pub const MARGIN: f64 = 0.06;

/// The same for items and boots. A path takes many of them and their discounts add up, so there
/// they only tell one path from another: whether anything is bought is asked of the fights alone.
pub const ITEM_MARGIN: f64 = 0.06;

/// The seconds a minute that a choice has to be ahead by when it was made `times` and the most
/// made one in its place `most`, both counted in the same matches.
pub fn handicap(most: f64, times: f64) -> f64 {
    behind(MARGIN, most, times)
}

/// The same of an item or a pair of boots.
pub fn item_handicap(most: f64, times: f64) -> f64 {
    behind(ITEM_MARGIN, most, times)
}

fn behind(margin: f64, most: f64, times: f64) -> f64 {
    if times <= 0.0 || most <= times {
        return 0.0;
    }
    margin * (most / times).ln()
}

/// What the items of a path have to be ahead by. Empty where nothing is known of how often they are
/// made, which holds nothing against any of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Handicap {
    /// By the place of a finished item, counted from the first of the match: the last one stands for
    /// all the places after it.
    pub places: [BTreeMap<u32, f64>; 3],
    pub boots: BTreeMap<u32, f64>,
    /// What answers the enemies: it has nothing to prove for being rare, and no tie gives it up.
    pub answers: BTreeSet<u32>,
}

impl Handicap {
    fn at(&self, place: usize, id: u32) -> f64 {
        let last = self.places.len() - 1;
        let listed = self.places.get(place.min(last));
        listed
            .and_then(|listed| listed.get(&id))
            .map_or(0.0, |&x| x)
    }

    /// Of one item or pair of boots, bought after the finished items of `held`.
    pub fn of(&self, catalog: &Catalog, held: &[u32], id: u32) -> f64 {
        let taken = held.iter().filter_map(|&id| catalog.bought_as(id)).count();
        match catalog.kind(id) {
            Some(Kind::Finished) => self.at(taken, id),
            Some(Kind::Boots) => self.boots.get(&id).map_or(0.0, |&x| x),
            _ => 0.0,
        }
    }

    /// The least `id` has to be ahead by at the next place or any after it: for whoever does not
    /// know yet which of them it will take.
    pub fn least(&self, catalog: &Catalog, held: &[u32], id: u32) -> f64 {
        if catalog.kind(id) != Some(Kind::Finished) {
            return self.of(catalog, held, id);
        }
        let taken = held.iter().filter_map(|&id| catalog.bought_as(id)).count();
        let left = taken.min(self.places.len() - 1)..self.places.len();
        let each = left.map(|place| self.at(place, id));
        each.fold(f64::INFINITY, f64::min)
    }

    /// Each of `order` with what it has to be ahead by, bought by who already has `owned`: what is
    /// held is never asked about.
    pub(crate) fn each(
        &self,
        catalog: &Catalog,
        owned: &[Owned],
        order: &[u32],
    ) -> Vec<(u32, f64)> {
        let mut held: Vec<u32> = owned.iter().map(|one| one.id).collect();
        let costs = order.iter().map(|&id| {
            let cost = self.of(catalog, &held, id);
            held.push(id);
            (id, cost)
        });
        costs.collect()
    }

    /// Of all of `order` held at once.
    pub fn path(&self, catalog: &Catalog, owned: &[Owned], order: &[u32]) -> f64 {
        let each = self.each(catalog, owned, order);
        each.into_iter().map(|(_, cost)| cost).sum()
    }
}
