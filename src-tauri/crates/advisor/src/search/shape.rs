//! What a path may look like: how many items, which boots, and what may go together.

use super::apart::Apart;
use super::places::Places;
use super::timing::early;
use crate::catalog::{Catalog, Kind};
use crate::request::Request;
use crate::timeline::Player;

/// A path never plans more items than this, whatever the inventory could hold.
const MOST_ITEMS: usize = 6;

#[derive(Clone)]
pub(crate) struct Shape {
    /// How every path begins.
    pub lead: Vec<u32>,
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
    /// A free pair of boots is on its way, and none can be bought until it comes.
    pub(super) awaits: bool,
    pub places: Places,
    /// The first of the places that is still open.
    pub taken: usize,
    pub(super) apart: Apart,
    /// What the rest of the build has to go with: the finished items held, as they were bought,
    /// and what else was chosen.
    pub(super) with: Vec<u32>,
    /// How much of what else was chosen is not in `with`, for want of items.
    pub(super) let_go: usize,
}

impl Shape {
    pub fn new(catalog: &Catalog, player: &Player, request: &Request) -> Shape {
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

        let mut pool: Vec<u32> = match &request.candidates {
            Some(list) => list.clone(),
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
        let awaits = player.awaits_boots(catalog).is_some();
        let basic = catalog
            .iter()
            .find(|item| item.kind == Kind::BasicBoots && !ids.contains(&item.id))
            .map(|item| item.id)
            .filter(|_| !boots.is_empty() && !awaits);
        let holds_basic = ids
            .iter()
            .any(|&id| catalog.kind(id) == Some(Kind::BasicBoots));
        let held: Vec<u32> = owned
            .iter()
            .filter_map(|&id| catalog.bought_as(id))
            .collect();
        let worn = owned.iter().filter_map(|&id| catalog.worn_as(id));
        let going: Vec<u32> = worn.chain(request.going.iter().copied()).collect();
        let shape = Shape {
            lead: Vec::new(),
            early: early(holds_basic, awaits, taken),
            awaits,
            needs_boots: !boots.is_empty(),
            places: request.places.clone(),
            taken: held.len(),
            apart: request.apart.clone(),
            with: Vec::new(),
            let_go: 0,
            item_slots,
            owned,
            items,
            boots,
            basic,
        };
        shape.after(held, &going)
    }

    /// The same for paths that all begin with these.
    pub fn led_by(self, lead: Vec<u32>) -> Shape {
        Shape { lead, ..self }
    }

    /// Whether `order` begins as it has to, as far as it goes.
    pub fn begins(&self, order: &[u32]) -> bool {
        order.iter().zip(&self.lead).all(|(id, first)| id == first)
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
    fn holds(&self, catalog: &Catalog, order: &[u32]) -> bool {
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
        self.begins(order)
            && self.waits(catalog, order)
            && basic <= 1
            && boots <= usize::from(self.needs_boots)
            && self.items_in(catalog, order) <= self.item_slots
            && catalog.legal(&held)
    }

    /// Whether `order` may be recommended.
    pub fn valid(&self, catalog: &Catalog, order: &[u32]) -> bool {
        self.holds(catalog, order) && self.placed(catalog, order)
    }

    /// Whether `id` may come next in a path.
    pub fn allows(&self, catalog: &Catalog, order: &[u32], id: u32) -> bool {
        self.valid(catalog, &[order, &[id]].concat())
    }

    /// Whether `id` can be held with all of `order`, wherever it may be recommended.
    pub fn fits(&self, catalog: &Catalog, order: &[u32], id: u32) -> bool {
        self.holds(catalog, &[order, &[id]].concat())
    }
}
