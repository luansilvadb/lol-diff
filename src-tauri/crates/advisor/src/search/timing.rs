//! When boots are still part of a path: left for its end, they are as good as left out.

use super::shape::Shape;
use crate::catalog::{Catalog, Kind};

/// Items, those held included, that may come ahead of the first pair of boots. A pair left for
/// the end of a path is one the match does not reach, which is the same as leaving it out.
const ITEMS_BEFORE_BOOTS: usize = 2;

/// How many more items a path may complete before its first boots, with `taken` held already;
/// no limit once the basic pair is held. Whoever `awaits` a free one has to buy something else first.
pub(super) fn early(holds_basic: bool, awaits: bool, taken: usize) -> Option<usize> {
    let left = ITEMS_BEFORE_BOOTS.saturating_sub(taken);
    (!holds_basic).then(|| left.max(usize::from(awaits)))
}

impl Shape {
    /// Whether `order` asks for no boots before they are sold: with a free pair on its way the basic
    /// one is never paid for, and no other can be the next purchase.
    pub(super) fn waits(&self, catalog: &Catalog, order: &[u32]) -> bool {
        let basic = |&id: &u32| catalog.kind(id) == Some(Kind::BasicBoots);
        let first = order.first().is_some_and(|&id| catalog.is_boots(id));
        !self.awaits || !(first || order.iter().any(basic))
    }

    /// `order` with the item after them ahead of boots that cannot be the next purchase yet.
    pub fn put_off(&self, catalog: &Catalog, mut order: Vec<u32>) -> Vec<u32> {
        let item = order.iter().position(|&id| !catalog.is_boots(id));
        if let Some(at) = item.filter(|_| self.awaits) {
            let item = order.remove(at);
            order.insert(0, item);
        }
        order
    }

    /// Whether `order` has the boots it needs, and soon enough for them to count.
    pub fn shod(&self, catalog: &Catalog, order: &[u32]) -> bool {
        if !self.needs_boots {
            return true;
        }
        let ahead = order
            .iter()
            .take_while(|&&id| !catalog.is_boots(id))
            .count();
        self.has_boots(catalog, order) && self.early.is_none_or(|early| ahead <= early)
    }

    /// `order` with its boots brought forward to where they count, if they come later.
    pub fn brought_forward(&self, catalog: &Catalog, order: &[u32]) -> Option<Vec<u32>> {
        let early = self.early?;
        let at = order.iter().position(|&id| catalog.is_boots(id))?;
        (at > early).then(|| {
            let mut sooner = order.to_vec();
            let pair = sooner.remove(at);
            sooner.insert(early, pair);
            sooner
        })
    }
}
