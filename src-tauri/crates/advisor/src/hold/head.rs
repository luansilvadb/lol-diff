//! The start of a path that stays whatever is found of the rest: the next item, once it may not
//! change, and all that the gold at hand already goes to.

use crate::catalog::Kind;
use crate::changes::Open;
use crate::search::{completed, Context, Found, Shape};
use crate::stage::Situation;
use crate::timeline::Bag;
use crate::value::memo::Evaluator;
use crate::Catalog;

/// The place of the next item: the basic pair is only a stop on the way.
pub(super) fn next_item(catalog: &Catalog, order: &[u32]) -> Option<usize> {
    let basic = |&id: &u32| catalog.kind(id) == Some(Kind::BasicBoots);
    order.iter().position(|id| !basic(id))
}

/// Whether both paths go for the same next item.
pub(crate) fn is_same_next(catalog: &Catalog, order: &[u32], other: &[u32]) -> bool {
    let next = |order: &[u32]| order.get(next_item(catalog, order)?).copied();
    next(order) == next(other)
}

/// Whether a part of this one is in the bag.
fn is_begun(ctx: &Context, id: u32) -> bool {
    let owned = Bag::from_owned(ctx.catalog, &ctx.player.owned).ids();
    !ctx.catalog.recipe(id, &owned).consumed().is_empty()
}

/// The start of `order` that stays whatever a search finds. `reached`: how much of it the gold
/// already goes to.
pub(super) fn lead(ctx: &Context, order: &[u32], open: Open, reached: usize) -> Vec<u32> {
    let Some(next) = next_item(ctx.catalog, order) else {
        return Vec::new();
    };
    // Before a match nobody has bought anything: the bag has the start that was assumed.
    let playing = ctx.player.minute > 0.0;
    let begun = playing && order.get(next).is_some_and(|&id| is_begun(ctx, id));
    match open {
        Open::Everything if !begun => Vec::new(),
        _ => order.iter().copied().take(reached.max(next + 1)).collect(),
    }
}

/// `found` with `head` before all the rest of it.
pub(super) fn headed(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    head: &[u32],
    mut found: Found,
) -> Found {
    found.rival = found.rival.filter(|(path, _)| path.0.starts_with(head));
    if found.order.starts_with(head) {
        return found;
    }
    let mut order = head.to_vec();
    for &id in &found.order {
        if shape.fits(ctx.catalog, &order, id) {
            order.push(id);
        }
    }
    let order = shape.agreed(ctx.catalog, &order, head.len());
    let order = completed(ctx, eval, shape, situation, order);
    let value = ctx.exact(eval, std::slice::from_ref(&order));
    Found {
        value: value.first().copied().unwrap_or(0.0),
        order,
        ..found
    }
}
