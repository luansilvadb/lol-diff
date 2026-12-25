//! The finalists of the beam valued in full, then polished by small changes.

use std::collections::BTreeMap;

use super::beam::Node;
use super::complete::complete;
use super::context::Context;
use super::moves::neighbours;
use super::prune::Pool;
use super::shape::Shape;
use crate::value::memo::Evaluator;

/// Rounds of small changes from each starting path, while they help and the budget lasts.
const ROUNDS: usize = 3;
/// Best paths polished, of different items.
const STARTS: usize = 3;
/// Finalists also tried without their boots.
const BARE: usize = 4;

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
    for node in nodes.into_iter().take(ctx.config.finalists) {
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
    orders.sort();
    orders.dedup();
    let found = ctx.exact(eval, &orders);
    let mut seen: BTreeMap<Vec<u32>, f64> = orders.into_iter().zip(found).collect();
    for (order, value) in starts(ctx, shape, &seen) {
        polish(ctx, eval, shape, pool, &mut seen, order, value);
    }
    seen.into_iter().collect()
}

/// The best paths of different items, and the best one with its boots in time if none is.
fn starts(ctx: &Context, shape: &Shape, seen: &BTreeMap<Vec<u32>, f64>) -> Vec<(Vec<u32>, f64)> {
    let mut ranked: Vec<(&Vec<u32>, &f64)> = seen.iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let mut sets: Vec<Vec<u32>> = Vec::new();
    let mut out = Vec::new();
    for &(order, &value) in &ranked {
        let mut set = order.clone();
        set.sort_unstable();
        if !sets.contains(&set) {
            sets.push(set);
            out.push((order.clone(), value));
        }
        if out.len() == STARTS {
            break;
        }
    }
    if !out.iter().any(|(order, _)| shape.shod(ctx.catalog, order)) {
        let shod = ranked.iter().find(|(o, _)| shape.shod(ctx.catalog, o));
        out.extend(shod.map(|&(order, &value)| (order.clone(), value)));
    }
    out
}

/// Takes the best small change again and again.
fn polish(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    pool: &Pool,
    seen: &mut BTreeMap<Vec<u32>, f64>,
    mut order: Vec<u32>,
    mut value: f64,
) {
    for _ in 0..ROUNDS {
        if eval.calls() >= ctx.config.budget {
            break;
        }
        let around = neighbours(ctx.catalog, shape, pool, &order);
        let new: Vec<Vec<u32>> = around
            .iter()
            .filter(|n| !seen.contains_key(*n))
            .cloned()
            .collect();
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
