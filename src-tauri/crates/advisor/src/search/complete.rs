//! A path the beam left short, filled up so that it can be valued in full.

use super::context::Context;
use super::prune::Pool;
use super::shape::Shape;

/// Fills the places a path did not reach: the best of the others, and boots if it has none.
pub(super) fn complete(ctx: &Context, shape: &Shape, pool: &Pool, order: &mut Vec<u32>) {
    let worth = |id: u32| pool.worth.get(&id).copied().unwrap_or(0.0);
    let mut spare = pool.items.clone();
    spare.sort_by(|&a, &b| worth(b).total_cmp(&worth(a)).then(a.cmp(&b)));
    for id in spare {
        if shape.allows(ctx.catalog, order, id) {
            order.push(id);
        }
    }
    if !shape.has_boots(ctx.catalog, order) {
        let boots = pool.boots.iter().copied();
        if let Some(id) = boots
            .filter(|&id| shape.allows(ctx.catalog, order, id))
            .max_by(|&a, &b| worth(a).total_cmp(&worth(b)).then(b.cmp(&a)))
        {
            order.push(id);
        }
    }
}
