//! Small changes to a path, tried one at a time on the best ones.

use super::prune::Pool;
use super::shape::Shape;
use crate::catalog::{Catalog, Kind};

/// Places near the front whose targets change places: which of the last two comes first decides
/// nothing yet.
const MOVED_PLACES: usize = 5;
/// Places near the front where another item is tried; later ones hardly change the value.
const REPLACED_PLACES: usize = 4;
/// Items tried in each of those places.
const REPLACEMENTS: usize = 8;

/// The changed paths, each once, with what stopped making sense dropped.
struct Offers<'a> {
    catalog: &'a Catalog,
    shape: &'a Shape,
    from: &'a [u32],
    out: Vec<Vec<u32>>,
}

impl Offers<'_> {
    fn offer(&mut self, mut order: Vec<u32>) {
        let at = |kind: Kind| {
            order
                .iter()
                .position(|&id| self.catalog.kind(id) == Some(kind))
        };
        // Boots moved ahead of their own basic pair leave that step behind.
        if let (Some(boots), Some(basic)) = (at(Kind::Boots), at(Kind::BasicBoots)) {
            if basic > boots {
                order.remove(basic);
            }
        }
        if order != self.from
            && self.shape.valid(self.catalog, &order)
            && !self.out.contains(&order)
        {
            self.out.push(order);
        }
    }
}

pub(crate) fn neighbours(
    catalog: &Catalog,
    shape: &Shape,
    pool: &Pool,
    order: &[u32],
) -> Vec<Vec<u32>> {
    let mut offers = Offers {
        catalog,
        shape,
        from: order,
        out: Vec::new(),
    };
    // Any of the first targets to any other place among them.
    let moved = order.len().min(MOVED_PLACES);
    for from in 0..moved {
        for to in 0..moved {
            let mut moved = order.to_vec();
            let id = moved.remove(from);
            moved.insert(to, id);
            offers.offer(moved);
        }
    }
    let find = |kind: Kind| order.iter().position(|&id| catalog.kind(id) == Some(kind));
    if let Some(boots) = find(Kind::Boots) {
        for &other in &shape.boots {
            let mut changed = order.to_vec();
            changed[boots] = other;
            offers.offer(changed);
        }
        if let Some(basic) = shape.basic.filter(|b| !order.contains(b)) {
            for to in 0..boots {
                let mut early = order.to_vec();
                early.insert(to, basic);
                offers.offer(early);
            }
        }
    }
    if let Some(basic) = find(Kind::BasicBoots) {
        let mut without = order.to_vec();
        without.remove(basic);
        offers.offer(without);
    }
    let places = (0..order.len())
        .filter(|&at| !catalog.is_boots(order[at]))
        .take(REPLACED_PLACES);
    for at in places {
        for &id in pool.items.iter().take(REPLACEMENTS) {
            let mut changed = order.to_vec();
            changed[at] = id;
            offers.offer(changed);
        }
    }
    offers.out
}
