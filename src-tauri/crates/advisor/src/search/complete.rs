//! A path the beam left short, filled up so that it can be valued in full.

use super::context::Context;
use super::prune::Pool;
use super::shape::Shape;

/// Fills the places a path did not reach: the best of the others, and boots if it has none. Those
/// left out of the pool come after it, for a path that few of the pool go with.
pub(super) fn complete(ctx: &Context, shape: &Shape, pool: &Pool, order: &mut Vec<u32>) {
    let worth = |id: u32| pool.worth.get(&id).copied().unwrap_or(0.0);
    for spare in [&pool.items, &shape.items] {
        if shape.items_in(ctx.catalog, order) < shape.item_slots {
            let mut spare = spare.clone();
            spare.sort_by(|&a, &b| worth(b).total_cmp(&worth(a)).then(a.cmp(&b)));
            *order = shape.arranged(ctx.catalog, [order.as_slice(), &spare].concat());
        }
    }
    if !shape.has_boots(ctx.catalog, order) {
        let best = |boots: &[u32]| {
            let boots = boots.iter().copied();
            boots
                .filter(|&id| shape.allows(ctx.catalog, order, id))
                .max_by(|&a, &b| worth(a).total_cmp(&worth(b)).then(b.cmp(&a)))
        };
        let boots = best(&pool.boots).or_else(|| best(&shape.boots));
        order.extend(boots);
    }
}
