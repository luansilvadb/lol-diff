//! A path the beam left short, filled up so that it can be valued in full.

use super::context::Context;
use super::prune::Pool;
use super::shape::Shape;

/// Fills the places a path did not reach: the best of the others, and boots if it has none. Those
/// left out of the pool come after it, for a path that few of the pool go with.
pub(super) fn complete(ctx: &Context, shape: &Shape, pool: &Pool, order: &mut Vec<u32>) {
    for spare in [&pool.items, &shape.items] {
        while shape.items_in(ctx.catalog, order) < shape.item_slots {
            let Some(next) = best(ctx, shape, pool, order, spare) else {
                break;
            };
            order.push(next);
        }
    }
    if !shape.has_boots(ctx.catalog, order) {
        let boots = best(ctx, shape, pool, order, &pool.boots)
            .or_else(|| best(ctx, shape, pool, order, &shape.boots));
        order.extend(boots);
    }
}

/// The one of `spare` to come next: what it gives on its own, less what it has to be ahead by at
/// the place it would take.
fn best(ctx: &Context, shape: &Shape, pool: &Pool, order: &[u32], spare: &[u32]) -> Option<u32> {
    let owned = ctx.player.owned.iter().map(|one| one.id);
    let held: Vec<u32> = owned.chain(order.iter().copied()).collect();
    let worth = |id: u32| {
        let worth = pool.worth.get(&id).copied().unwrap_or(0.0);
        worth - ctx.handicap.of(ctx.catalog, &held, id)
    };
    let allowed = spare.iter().copied();
    allowed
        .filter(|&id| shape.allows(ctx.catalog, order, id))
        .max_by(|&a, &b| worth(a).total_cmp(&worth(b)).then(b.cmp(&a)))
}
