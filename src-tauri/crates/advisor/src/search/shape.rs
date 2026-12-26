//! What a path may look like: how many items, which boots, and what may go together.

use super::timing::early;
use crate::catalog::{Catalog, Kind};
use crate::timeline::Player;

/// A path never plans more items than this, whatever the inventory could hold.
const MOST_ITEMS: usize = 6;

pub(crate) struct Shape {
    /// Finished things already held.
    owned: Vec<u32>,
    pub items: Vec<u32>,
    pub boots: Vec<u32>,
    /// The basic pair, which may be bought long before it is finished.
    pub basic: Option<u32>,
    pub item_slots: usize,
    pub needs_boots: bool,
    /// Items a path may still complete before its first boots; None with the basic pair held.
    pub early: Option<usize>,
}

impl Shape {
    pub fn new(catalog: &Catalog, player: &Player, candidates: Option<&[u32]>) -> Shape {
        let ids: Vec<u32> = player.owned.iter().map(|o| o.id).collect();
        let owned: Vec<u32> = ids
            .iter()
            .copied()
            .filter(|&id| catalog.is_complete(id))
            .collect();
        let has_boots = owned.iter().any(|&id| catalog.is_boots(id));
        let apart = usize::from(!player.slots.boots_apart);
        let taken = owned.iter().filter(|&&id| !catalog.is_boots(id)).count();
        let item_slots = player
            .slots
            .total
            .saturating_sub(taken + apart)
            .min(MOST_ITEMS);

        let mut pool: Vec<u32> = match candidates {
            Some(list) => list.to_vec(),
            None => catalog.iter().map(|item| item.id).collect(),
        };
        pool.sort_unstable();
        pool.dedup();
        let fits = |id: u32| {
            let mut all = owned.clone();
            all.push(id);
            let usable = player.ranged || catalog.get(id).is_some_and(|item| !item.ranged_only);
            usable && !ids.contains(&id) && catalog.legal(&all)
        };
        let of = |kind: Kind| -> Vec<u32> {
            pool.iter()
                .copied()
                .filter(|&id| catalog.kind(id) == Some(kind) && fits(id))
                .collect()
        };
        let items = of(Kind::Finished);
        let boots = if has_boots {
            Vec::new()
        } else {
            of(Kind::Boots)
        };
        let basic = catalog
            .iter()
            .find(|item| item.kind == Kind::BasicBoots && !ids.contains(&item.id))
            .map(|item| item.id)
            .filter(|_| !boots.is_empty());
        let holds_basic = ids
            .iter()
            .any(|&id| catalog.kind(id) == Some(Kind::BasicBoots));
        Shape {
            early: early(holds_basic, taken),
            needs_boots: !boots.is_empty(),
            item_slots,
            owned,
            items,
            boots,
            basic,
        }
    }

    /// The most targets a path has.
    pub fn length(&self) -> usize {
        self.item_slots + usize::from(self.needs_boots)
    }

    pub fn has_boots(&self, catalog: &Catalog, order: &[u32]) -> bool {
        order
            .iter()
            .any(|&id| catalog.kind(id) == Some(Kind::Boots))
    }

    pub fn items_in(&self, catalog: &Catalog, order: &[u32]) -> usize {
        order.iter().filter(|&&id| !catalog.is_boots(id)).count()
    }

    /// Whether the targets of `order` can all end up in the inventory, in this order.
    pub fn valid(&self, catalog: &Catalog, order: &[u32]) -> bool {
        let mut held = self.owned.clone();
        let (mut basic, mut boots) = (0, 0);
        for (position, &id) in order.iter().enumerate() {
            if order.iter().take(position).any(|&before| before == id) {
                return false;
            }
            match catalog.kind(id) {
                // Basic boots make sense only ahead of the pair they become part of.
                Some(Kind::BasicBoots) if boots == 0 => basic += 1,
                Some(Kind::BasicBoots) => return false,
                Some(Kind::Boots) => {
                    boots += 1;
                    held.push(id);
                }
                _ => held.push(id),
            }
        }
        basic <= 1
            && boots <= usize::from(self.needs_boots)
            && self.items_in(catalog, order) <= self.item_slots
            && catalog.legal(&held)
    }

    pub fn allows(&self, catalog: &Catalog, order: &[u32], id: u32) -> bool {
        let mut longer = order.to_vec();
        longer.push(id);
        self.valid(catalog, &longer)
    }
}
