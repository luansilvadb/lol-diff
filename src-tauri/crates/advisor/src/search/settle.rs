//! From the match with the usual gold back to the one that is played: the paths found there, valued
//! with the gold there is.

use std::collections::BTreeMap;

use super::beam::first_item;
use super::context::Context;
use super::pick::Valued;
use super::prune::Pool;
use super::refine::{polish, Seen};
use super::shape::Shape;
use super::steady::TIE;
use crate::value::memo::Evaluator;

/// Paths looked at again, best first: of all of them, and of those that begin as chosen.
const LOOKED: usize = 8;
const CHOSEN: usize = 6;
/// Rounds of small changes for the leader of each.
const ROUNDS: usize = 2;

fn best(ctx: &Context, seen: &Seen, first: Option<Option<u32>>) -> Option<Valued> {
    let begins = |order: &[u32]| first.is_none_or(|item| first_item(ctx.catalog, order) == item);
    let all = seen.iter().filter(|(order, _)| begins(order));
    let best = all.max_by(|a, b| a.1.total_cmp(b.1).then_with(|| b.0.cmp(a.0)));
    best.map(|(order, &value)| (order.clone(), value))
}

/// `found` valued with my own gold, and the first item to go for: `first`, unless with this gold
/// it is clearly worse than another.
pub(super) fn settle(
    ctx: &Context,
    eval: &mut Evaluator,
    (shape, pool): (&Shape, &Pool),
    (mut found, first): (Vec<Valued>, Option<u32>),
    idle: f64,
) -> (Vec<Valued>, Option<u32>) {
    found.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let chosen = |order: &[u32]| first_item(ctx.catalog, order) == first;
    let some = found.iter().take(LOOKED);
    let some = some.chain(found.iter().filter(|v| chosen(&v.0)).take(CHOSEN));
    // Those with boots in time, which the best ones may all be without.
    let shod = found.iter().filter(|v| shape.shod(ctx.catalog, &v.0));
    let shod = shod
        .clone()
        .take(1)
        .chain(shod.filter(|v| chosen(&v.0)).take(1));
    let mut orders: Vec<Vec<u32>> = some.chain(shod).map(|v| v.0.clone()).collect();
    orders.sort();
    orders.dedup();
    let values = ctx.exact(eval, &orders);
    let mut seen: Seen = orders.into_iter().zip(values).collect::<BTreeMap<_, _>>();
    // Each of the two is polished at least once, however dear it was to get here.
    let budget = ctx.config.budget;
    for begun in [Some(first), None] {
        if let Some(from) = best(ctx, &seen, begun) {
            polish(
                ctx,
                eval,
                shape,
                pool,
                &mut seen,
                from,
                (ROUNDS, budget.max(eval.calls() + 1)),
            );
        }
    }
    let kept = match (best(ctx, &seen, Some(first)), best(ctx, &seen, None)) {
        (Some(mine), Some(top)) if mine.1 < top.1 - TIE * ctx.gain(&top.0, top.1, idle) => {
            first_item(ctx.catalog, &top.0)
        }
        _ => first,
    };
    (seen.into_iter().collect(), kept)
}
