//! A held path that no longer takes all the room there is: what was sold, or bought and given
//! back, left a place behind, and the fights choose what takes it.

use super::best::best;
use crate::search::context::Context;
use crate::search::shape::Shape;
use crate::search::steady;
use crate::stage::Situation;
use crate::value::memo::Evaluator;

/// `order` with the places there is room for filled, after all that is in it: what was told keeps
/// its turn. Boots that are missing go where they still count.
pub(crate) fn completed(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    mut order: Vec<u32>,
) -> Vec<u32> {
    let shod = !shape.needs_boots || shape.has_boots(ctx.catalog, &order);
    if shod && shape.items_in(ctx.catalog, &order) >= shape.item_slots {
        return order;
    }
    // In the match as it usually is by now, as the search chooses what to go for.
    let usual = steady::usual(ctx);
    let level = (usual != 1.0).then(|| ctx.with_gold(usual));
    let mut calm = eval.usual();
    {
        let ctx = level.as_ref().unwrap_or(ctx);
        let eval = calm.as_mut().unwrap_or(eval);
        while let Some(id) = next(ctx, eval, shape, situation, &order, &shape.items) {
            order.push(id);
        }
        let pair = (!shod).then(|| next(ctx, eval, shape, situation, &order, &shape.boots));
        if let Some(pair) = pair.flatten() {
            order.push(pair);
            let sooner = shape.brought_forward(ctx.catalog, &order);
            order = shape.put_off(ctx.catalog, sooner.unwrap_or(order));
        }
    }
    eval.count(calm.map_or(0, |calm| calm.calls()));
    order
}

/// The one of `among` to come after `order`; none when no one may, or nobody waits for it.
fn next(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    order: &[u32],
    among: &[u32],
) -> Option<u32> {
    if eval.stopped() {
        return None;
    }
    // What is there was settled before, and is not asked about again.
    let shape = shape.clone().led_by(order.to_vec());
    let allowed = among.iter().copied();
    let others: Vec<u32> = allowed
        .filter(|&id| shape.allows(ctx.catalog, order, id))
        .collect();
    best(ctx, eval, situation, order, &others)
}
