//! The inventory: its places, what a purchase uses up and what is sold to make room.

use super::{Owned, Slots};
use crate::catalog::{Catalog, Kind};

/// Share of the price given back for a starting item, and for any other one.
const STARTER_REFUND: f64 = 0.4;
const PART_REFUND: f64 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slot {
    pub id: u32,
    /// Minute its growth started, inherited from a part that was already growing.
    pub since: f64,
    /// Not there when the timeline began.
    pub new: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Bag {
    pub slots: Vec<Slot>,
}

impl Bag {
    pub fn from_owned(catalog: &Catalog, owned: &[Owned]) -> Bag {
        let slots = owned
            .iter()
            .filter(|o| catalog.kind(o.id).is_some_and(|k| k != Kind::Extra))
            .map(|o| Slot {
                id: o.id,
                since: o.since,
                new: false,
            })
            .collect();
        Bag { slots }
    }

    pub fn ids(&self) -> Vec<u32> {
        self.slots.iter().map(|slot| slot.id).collect()
    }

    /// What of it was bought, the first bought first.
    pub fn bought(&self) -> Vec<u32> {
        let new = self.slots.iter().filter(|slot| slot.new);
        new.map(|slot| slot.id).collect()
    }

    pub fn has(&self, id: u32) -> bool {
        self.slots.iter().any(|slot| slot.id == id)
    }

    /// Whether `id` still has a place once the `used` positions are gone.
    pub fn fits(&self, catalog: &Catalog, slots: Slots, used: &[usize], id: u32) -> bool {
        let stays = |at: &usize| !used.contains(at);
        let kept = (0..self.slots.len()).filter(stays);
        let shod = |at: usize| {
            let slot = self.slots.get(at);
            slot.is_some_and(|slot| catalog.is_boots(slot.id))
        };
        let boots = catalog.is_boots(id) || kept.clone().any(shod);
        let apart = usize::from(slots.boots_apart && boots);
        kept.count() + 1 - apart <= slots.total
    }

    /// Puts `id` in, using up the `used` positions.
    pub fn take(&mut self, catalog: &Catalog, ranged: bool, id: u32, used: &[usize], at: f64) {
        let name = |id: u32| Some(catalog.get(id)?.growth(ranged)?.name.as_str());
        let mine = name(id);
        let since = used
            .iter()
            .filter_map(|&at| self.slots.get(at))
            .filter(|slot| mine.is_some() && name(slot.id) == mine)
            .map(|slot| slot.since)
            .fold(at, f64::min);
        let mut gone = used.to_vec();
        gone.sort_unstable_by(|a, b| b.cmp(a));
        gone.dedup();
        for position in gone {
            if position < self.slots.len() {
                self.slots.remove(position);
            }
        }
        self.slots.push(Slot {
            id,
            since,
            new: true,
        });
    }

    /// Puts in something that was not bought.
    pub fn give(&mut self, id: u32, at: f64) {
        self.slots.push(Slot {
            id,
            since: at,
            new: false,
        });
    }

    /// Sells the least wanted thing outside `keep`: a starting item first, then a loose part.
    pub fn sell(&mut self, catalog: &Catalog, keep: &[usize]) -> Option<(u32, f64)> {
        let offer = |at: usize| -> Option<(u8, f64, u32, usize)> {
            let item = catalog.get(self.slots.get(at)?.id)?;
            let (rank, share) = match item.kind {
                Kind::Starter => (0, STARTER_REFUND),
                // The jungle companion is used up by itself; it gives nothing back.
                Kind::Jungle => (1, 0.0),
                Kind::Component | Kind::BasicBoots => (2, PART_REFUND),
                _ => return None,
            };
            Some((rank, item.price * share, item.id, at))
        };
        let best = (0..self.slots.len())
            .filter(|at| !keep.contains(at))
            .filter_map(offer)
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)))?;
        self.slots.remove(best.3);
        Some((best.2, best.1.floor()))
    }
}
