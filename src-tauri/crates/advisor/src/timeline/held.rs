//! What an inventory amounts to at a minute: stacks piled up, transformations done.

use super::bag::{Bag, Slot};
use crate::catalog::Catalog;
use crate::economy::growth::{minutes_to_full, quantize, units_after};
use crate::judge::{Held, HeldItem};
use crate::lane::Lane;

/// The longest chain of an item turning into another (the support quest has two steps).
const MAX_TURNS: u8 = 3;

impl Bag {
    /// Whether what it holds changes with time, so that it has to be read minute by minute.
    pub(crate) fn grows(&self, catalog: &Catalog, ranged: bool) -> bool {
        self.slots.iter().any(|slot| {
            catalog
                .get(slot.id)
                .is_some_and(|item| item.growth(ranged).is_some())
        })
    }

    pub(crate) fn held(&self, catalog: &Catalog, lane: Lane, ranged: bool, at: f64) -> Held {
        let items = self
            .slots
            .iter()
            .map(|slot| resolve(catalog, *slot, lane, ranged, at))
            .collect();
        Held::new(items)
    }
}

fn resolve(catalog: &Catalog, slot: Slot, lane: Lane, ranged: bool, at: f64) -> HeldItem {
    let (mut id, mut since) = (slot.id, slot.since);
    for _ in 0..MAX_TURNS {
        let Some(growth) = catalog.get(id).and_then(|item| item.growth(ranged)) else {
            break;
        };
        if let (Some(full), Some(next)) = (minutes_to_full(growth, lane), growth.becomes) {
            if at - since >= full && catalog.get(next).is_some() {
                since += full;
                id = next;
                continue;
            }
        }
        let units = units_after(growth, lane, at - since);
        // Equal states are asked about once: between two marks nothing changes.
        let marks = catalog.get(id).and_then(|item| item.marks.as_ref());
        let units = match marks {
            Some(marks) => marks
                .iter()
                .copied()
                .filter(|mark| units >= mark - 1e-9)
                .fold(0.0, f64::max),
            None => quantize(growth, lane, units),
        };
        return HeldItem { id, units };
    }
    HeldItem { id, units: 0.0 }
}
