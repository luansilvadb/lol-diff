//! When boots are still part of a path: left for its end, they are as good as left out.

use super::shape::Shape;
use crate::catalog::Catalog;

/// Items, those held included, that may come ahead of the first pair of boots. A pair left for
/// the end of a path is one the match does not reach, which is the same as leaving it out.
const ITEMS_BEFORE_BOOTS: usize = 2;

/// How many more items a path may complete before its first boots, with `taken` held already;
/// no limit once the basic pair is held.
pub(super) fn early(holds_basic: bool, taken: usize) -> Option<usize> {
    (!holds_basic).then(|| ITEMS_BEFORE_BOOTS.saturating_sub(taken))
}

impl Shape {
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
