//! Paths grown one target at a time, keeping the best few. Two orders of the same targets leave
//! the same inventory behind, so only the better one goes on: that is what makes it nearly exact.

use std::collections::BTreeMap;

use super::context::Context;
use super::pick::order_key;
use super::prune::Pool;
use super::screen::screen;
use super::shape::Shape;
use crate::value::memo::Evaluator;
use crate::value::profile::{values, Profile};

/// Paths kept after each target; the first one keeps every start.
const WIDTHS: [usize; 7] = [32, 14, 12, 8, 8, 6, 6];
/// Paths with boots kept even when others look better, so boots stay in the running.
const BOOTS_KEPT: usize = 2;

pub(crate) struct Node {
    pub order: Vec<u32>,
    pub value: f64,
}

fn width(level: usize, calls: usize, budget: usize) -> usize {
    let width = WIDTHS[level.min(WIDTHS.len() - 1)];
    // Past half the budget the search narrows; the rest is for the finalists.
    if calls > budget / 2 {
        (width / 2).max(3)
    } else {
        width
    }
}

pub(crate) fn beam(ctx: &Context, eval: &mut Evaluator, shape: &Shape, pool: &Pool) -> Vec<Node> {
    let catalog = ctx.catalog;
    let moves: Vec<u32> = pool.items.iter().chain(&pool.boots).copied().collect();
    let mut frontier = vec![Node {
        order: Vec::new(),
        value: 0.0,
    }];
    for level in 0..shape.length() {
        let mut orders = Vec::new();
        for node in &frontier {
            for &id in &moves {
                if shape.allows(catalog, &node.order, id) {
                    let mut order = node.order.clone();
                    order.push(id);
                    orders.push(order);
                }
            }
        }
        if orders.is_empty() {
            break;
        }
        let screened: Vec<(Profile, f64)> = orders
            .iter()
            .map(|order| screen(ctx, eval, order, pool.rate))
            .collect();
        let (profiles, ready): (Vec<Profile>, Vec<f64>) = screened.into_iter().unzip();
        let found = values(eval, &profiles);
        let finished = ready.iter().all(|&at| at > ctx.horizon());

        let mut by_set: BTreeMap<Vec<u32>, Node> = BTreeMap::new();
        for (order, value) in orders.into_iter().zip(found) {
            let mut set = order.clone();
            set.sort_unstable();
            let better = by_set.get(&set).is_none_or(|old| {
                value > old.value
                    || value == old.value
                        && order_key(catalog, &order) < order_key(catalog, &old.order)
            });
            if better {
                by_set.insert(set, Node { order, value });
            }
        }
        let mut nodes: Vec<Node> = by_set.into_values().collect();
        nodes.sort_by(|a, b| {
            b.value
                .total_cmp(&a.value)
                .then_with(|| order_key(catalog, &a.order).cmp(&order_key(catalog, &b.order)))
        });
        let keep = width(level, eval.calls(), ctx.config.budget);
        let mut boots = 0;
        let mut place = 0;
        nodes.retain(|node| {
            let has = shape.needs_boots && shape.shod(catalog, &node.order);
            let stays = place < keep || (has && boots < BOOTS_KEPT);
            boots += usize::from(stays && has);
            place += 1;
            stays
        });
        frontier = nodes;
        // Nothing further would be ready before the horizon: it cannot change the value.
        if finished {
            break;
        }
    }
    frontier
}
