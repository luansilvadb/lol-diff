//! The finalists of the beam valued in full, then polished by small changes.

use std::collections::BTreeMap;

use super::beam::{leaders, Node};
use super::complete::complete;
use super::context::Context;
use super::moves::neighbours;
use super::prune::Pool;
use super::screen::screen;
use super::shape::Shape;
use super::starts::{eased, fronts, starts};
use crate::value::memo::Evaluator;
use crate::value::profile::{values, Profile};

/// Every start gets a round of small changes, which is enough to see which ones lead; those get
/// this many more, while they help and the budget lasts.
const LEAD: usize = 2;
const ROUNDS: usize = 3;
/// Finalists also tried without their boots.
const BARE: usize = 2;

/// Paths valued in full.
pub(super) type Seen = BTreeMap<Vec<u32>, f64>;

/// Every path valued in full, with its value.
pub(crate) fn refine(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    pool: &Pool,
    nodes: Vec<Node>,
    preferred: Option<&[u32]>,
) -> Vec<(Vec<u32>, f64)> {
    let mut orders: Vec<Vec<u32>> = Vec::new();
    for node in leaders(ctx.catalog, nodes, ctx.config.finalists) {
        let mut order = node.order;
        complete(ctx, shape, pool, &mut order);
        orders.push(order);
    }
    orders.extend(preferred.map(<[u32]>::to_vec));
    // Each also with its boots brought forward, so that putting them off is always compared.
    let sooner: Vec<Vec<u32>> = orders
        .iter()
        .filter_map(|order| shape.brought_forward(ctx.catalog, order))
        .collect();
    orders.extend(sooner);
    // The same paths without boots, to see by how much boots lose if they do.
    let bare: Vec<Vec<u32>> = orders
        .iter()
        .take(BARE)
        .filter(|order| shape.has_boots(ctx.catalog, order))
        .map(|order| {
            let mut bare: Vec<u32> = order
                .iter()
                .copied()
                .filter(|&id| !ctx.catalog.is_boots(id))
                .collect();
            // Without boots, one more item has a place.
            for &id in &pool.items {
                if shape.allows(ctx.catalog, &bare, id) {
                    bare.push(id);
                }
            }
            bare
        })
        .collect();
    orders.extend(bare);
    orders.retain(|order| shape.begins(order));
    orders.sort();
    orders.dedup();
    let found = ctx.exact(eval, &orders);
    let mut seen: Seen = orders.into_iter().zip(found).collect();
    // Whoever asks for a rough path, which its budget says, can do without the last few parts in a
    // hundred that other first items and the basic pair bring.
    let left = eval.calls() < ctx.config.budget;
    if let Some((best, _)) = starts(ctx, shape, &seen).first().filter(|_| left) {
        let mut led = fronts(ctx, shape, pool, best);
        led.retain(|order| !seen.contains_key(order));
        let found = ctx.exact(eval, &led);
        seen.extend(led.into_iter().zip(found));
        // The beam knows nothing of the basic pair, which is often worth having long before the
        // rest: whoever leads is also tried with it.
        let leading = starts(ctx, shape, &seen);
        let mut early: Vec<Vec<u32>> = leading
            .iter()
            .flat_map(|(order, _)| eased(ctx, shape, order))
            .collect();
        early.retain(|order| !seen.contains_key(order));
        let found = ctx.exact(eval, &early);
        seen.extend(early.into_iter().zip(found));
    }
    // However dear it was to get here, the best path is polished once.
    let mut budget = ctx.config.budget.max(eval.calls() + 1);
    for from in starts(ctx, shape, &seen) {
        polish(ctx, eval, shape, pool, &mut seen, from, (1, budget));
        budget = ctx.config.budget;
    }
    for from in starts(ctx, shape, &seen).into_iter().take(LEAD) {
        polish(ctx, eval, shape, pool, &mut seen, from, (ROUNDS, budget));
    }
    seen.into_iter().collect()
}

/// The changes that a cheap look likes best. Most of them are plainly worse, and the look asks
/// little that the beam has not asked already.
fn promising(
    ctx: &Context,
    eval: &mut Evaluator,
    pool: &Pool,
    mut orders: Vec<Vec<u32>>,
) -> Vec<Vec<u32>> {
    if orders.len() <= ctx.config.changes {
        return orders;
    }
    let looks = orders
        .iter()
        .map(|order| screen(ctx, eval, order, pool.rate).0);
    let looks: Vec<Profile> = looks.collect();
    let mut ranked: Vec<(f64, Vec<u32>)> = values(eval, &looks).into_iter().zip(orders).collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    orders = ranked.into_iter().map(|(_, order)| order).collect();
    orders.truncate(ctx.config.changes);
    orders
}

/// Takes the best small change again and again, at most `rounds` times and until `budget` questions
/// were asked.
pub(super) fn polish(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    pool: &Pool,
    seen: &mut Seen,
    (mut order, mut value): (Vec<u32>, f64),
    (rounds, budget): (usize, usize),
) {
    for _ in 0..rounds {
        if eval.calls() >= budget || eval.stopped() {
            break;
        }
        let around = neighbours(ctx.catalog, shape, pool, &order);
        let new = around.iter().filter(|n| !seen.contains_key(*n));
        let new = promising(ctx, eval, pool, new.cloned().collect());
        let found = ctx.exact(eval, &new);
        seen.extend(new.into_iter().zip(found));
        // A path with its boots in time is polished without putting them off.
        let shod = shape.shod(ctx.catalog, &order);
        let best = around
            .into_iter()
            .filter(|n| !shod || shape.shod(ctx.catalog, n))
            .filter_map(|n| Some((*seen.get(&n)?, n)))
            .max_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
        match best {
            Some((better, other)) if better > value + 1e-9 => (order, value) = (other, better),
            _ => break,
        }
    }
}
