//! A pair of boots that comes for nothing. The rune that brings it keeps its owner from buying any
//! until then, and gold meant for boots goes to what comes after them in the meantime.

use super::bag::Bag;
use super::shop::Shopper;

impl Shopper<'_> {
    /// Whether the game does not sell `id` yet.
    pub(super) fn is_barred(&self, id: u32) -> bool {
        self.free_boots.is_some() && self.catalog.is_boots(id)
    }

    /// The target of `order` to spend on: the next one, or while that cannot be had the one after.
    pub(super) fn target(&self, order: &[u32]) -> Option<u32> {
        let left = order.get(self.next..)?;
        let next = left.first().copied();
        if !next.is_some_and(|id| self.is_barred(id)) {
            return next;
        }
        let open = |id: &u32| !self.is_barred(*id) && !self.bag.has(*id);
        left.iter().copied().find(open)
    }

    /// Takes in the free pair if it comes between these two minutes and there is a place for it.
    /// Answers when it did.
    pub(super) fn receive(&mut self, from: f64, to: f64) -> Option<f64> {
        let at = self.free_boots?.max(from);
        let id = self.catalog.basic_boots()?;
        if at > to || !self.bag.fits(self.catalog, self.slots, &[], id) {
            return None;
        }
        self.free_boots = None;
        self.bag.give(id, at);
        Some(at)
    }

    /// Goes on to minute `to`: the pair comes wherever its owner is, and not on a trip to base.
    pub(super) fn wait(&mut self, states: &mut Vec<(f64, Bag)>, to: f64) {
        let from = states.last().map_or(to, |(from, _)| *from);
        if let Some(at) = self.receive(from, to) {
            states.push((at, self.bag.clone()));
        }
    }
}
