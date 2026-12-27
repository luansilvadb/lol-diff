//! What a player buys on one trip to the shop, following an order of targets.

use super::bag::Bag;
use super::Slots;
use crate::catalog::Catalog;

/// No single sale gives back more than this.
const MOST_REFUND: f64 = 1000.0;
/// More buys than a whole inventory takes, part by part: a recipe that is broken must not be
/// bought for ever.
const MOST_BUYS: usize = 100;

pub(crate) struct Shopper<'a> {
    pub catalog: &'a Catalog,
    pub slots: Slots,
    pub ranged: bool,
    pub bag: Bag,
    pub gold: f64,
    /// Position in the order of the target being built.
    pub next: usize,
    pub completed: Vec<(u32, f64)>,
    pub sold: Vec<u32>,
    /// Buying from a list: nothing on it is sold to make room for the rest of it.
    pub listed: bool,
    /// When a pair of boots comes for nothing. Until it does none can be bought.
    pub free_boots: Option<f64>,
}

impl Shopper<'_> {
    /// Buys `id`, a target of `order` or a part of one, if gold and room allow. Room is made by
    /// selling.
    pub fn buy(&mut self, order: &[u32], id: u32, at: f64) -> bool {
        if self.is_barred(id) {
            return false;
        }
        let node = self.catalog.recipe(id, &self.bag.ids());
        // Most tries fail for want of gold, so that is settled before anything is copied.
        if node.missing(self.catalog) > self.gold + MOST_REFUND {
            return false;
        }
        let used = node.consumed();
        if self.bag.fits(self.catalog, self.slots, &used, id) {
            let cost = node.missing(self.catalog);
            if cost > self.gold + 1e-9 {
                return false;
            }
            self.bag.take(self.catalog, self.ranged, id, &used, at);
            self.gold -= cost;
            return true;
        }
        let mut bag = self.bag.clone();
        // Best is something no target ahead is made of; what the one being built is made of is
        // never sold, or it would be bought right back, losing gold at every trip.
        let ahead = self.made_of(order, usize::MAX, &used);
        let current = self.made_of(order, 1, &used);
        let Some((item, refund)) = bag
            .sell(self.catalog, &ahead)
            .or_else(|| bag.sell(self.catalog, &current))
        else {
            return false;
        };
        // Selling moves positions, so the recipe is laid over the bag again.
        let node = self.catalog.recipe(id, &bag.ids());
        let (used, cost) = (node.consumed(), node.missing(self.catalog));
        if cost > self.gold + refund + 1e-9 || !bag.fits(self.catalog, self.slots, &used, id) {
            return false;
        }
        bag.take(self.catalog, self.ranged, id, &used, at);
        self.bag = bag;
        self.gold += refund - cost;
        self.sold.push(item);
        true
    }

    /// `used`, what is not to be sold and the bag positions the recipes of the next `targets` still
    /// to get would use.
    fn made_of(&self, order: &[u32], targets: usize, used: &[usize]) -> Vec<usize> {
        let ids = self.bag.ids();
        let pending = order.get(self.next..).unwrap_or_default();
        let mut keep = used.to_vec();
        if self.listed {
            let slots = self.bag.slots.iter().enumerate();
            keep.extend(slots.filter(|(_, slot)| slot.new).map(|(at, _)| at));
        }
        for &target in pending.iter().filter(|&&t| !self.bag.has(t)).take(targets) {
            keep.extend(self.catalog.recipe(target, &ids).consumed());
        }
        keep
    }

    /// Spends as much as it can on the order: whole targets first, else their biggest part.
    pub fn visit(&mut self, order: &[u32], at: f64) {
        for _ in 0..MOST_BUYS {
            let Some(target) = self.target(order) else {
                break;
            };
            if self.bag.has(target) {
                self.next += 1;
            } else if self.buy(order, target, at) {
                self.completed.push((target, at));
            } else if !self.buy_part(order, target, at) {
                break;
            }
        }
    }

    fn buy_part(&mut self, order: &[u32], target: u32, at: f64) -> bool {
        let node = self.catalog.recipe(target, &self.bag.ids());
        let mut parts = Vec::new();
        node.parts(&mut parts);
        let mut within: Vec<(f64, u32)> = parts
            .iter()
            .map(|part| (part.missing(self.catalog), part.id))
            .filter(|&(cost, _)| cost <= self.gold + MOST_REFUND)
            .collect();
        // A stable sort keeps the recipe's order between parts of one price.
        within.sort_by(|a, b| b.0.total_cmp(&a.0));
        within.into_iter().any(|(_, id)| self.buy(order, id, at))
    }
}
