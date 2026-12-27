//! Paths grown one target at a time, keeping the best few. Two orders of the same targets leave
//! the same inventory behind, so only the better one goes on: that is what makes it nearly exact.

use std::collections::BTreeMap;

use super::context::Context;
use super::pick::order_key;
use super::prune::Pool;
use super::screen::screen;
use super::shape::Shape;
use crate::catalog::Catalog;
use crate::value::memo::Evaluator;
use crate::value::profile::{values, Profile};

/// Paths kept after the first target, which is every start there is, and after each of the others.
const STARTS: usize = 32;
const WIDTH: usize = 4;
/// Targets planned one by one; the ones after them come so late that the best of what is left does.
const DEPTH: usize = 3;
/// Paths with boots kept even when others look better, so boots stay in the running.
const BOOTS_KEPT: usize = 2;
/// First items whose best path is kept to the end: the look of a path half built is off by more
/// than what separates them, and left alone all the paths soon begin with the same one.
pub(super) const FIRST_KEPT: usize = 4;

pub(crate) struct Node {
    pub order: Vec<u32>,
    pub value: f64,
}

/// The first target that is not a pair of boots.
pub(super) fn first_item(catalog: &Catalog, order: &[u32]) -> Option<u32> {
    order.iter().copied().find(|&id| !catalog.is_boots(id))
}

/// Picks out, of paths that come best first, the best one of each of the first items to be kept.
fn leading(catalog: &Catalog) -> impl FnMut(&Node) -> bool + '_ {
    let mut begun: Vec<Option<u32>> = Vec::new();
    move |node| {
        let item = first_item(catalog, &node.order);
        let leads = begun.len() < FIRST_KEPT && !begun.contains(&item);
        if leads {
            begun.push(item);
        }
        leads
    }
}

/// The best path of each of the first items, and then whatever else is best, `count` in all.
/// `nodes` come best first.
pub(super) fn leaders(catalog: &Catalog, nodes: Vec<Node>, count: usize) -> Vec<Node> {
    let (mut first, rest): (Vec<Node>, Vec<Node>) = nodes.into_iter().partition(leading(catalog));
    let left = count.saturating_sub(first.len());
    first.extend(rest.into_iter().take(left));
    first
}

fn width(level: usize, calls: usize, budget: usize) -> usize {
    let width = if level == 0 { STARTS } else { WIDTH };
    // Past half the budget the search narrows; the rest is for the finalists.
    if calls > budget / 2 {
        (width / 2).max(3)
    } else {
        width
    }
}

/// Each path with each of the targets it may take next.
fn longer(catalog: &Catalog, shape: &Shape, pool: &Pool, paths: &[Node]) -> Vec<Vec<u32>> {
    let mut orders = Vec::new();
    for node in paths {
        for &id in pool.items.iter().chain(&pool.boots) {
            if shape.allows(catalog, &node.order, id) {
                let mut order = node.order.clone();
                order.push(id);
                orders.push(order);
            }
        }
    }
    orders
}

/// The better order of each set of targets, best first.
fn best_orders(catalog: &Catalog, orders: Vec<Vec<u32>>, found: Vec<f64>) -> Vec<Node> {
    let mut by_set: BTreeMap<Vec<u32>, Node> = BTreeMap::new();
    for (order, value) in orders.into_iter().zip(found) {
        let mut set = order.clone();
        set.sort_unstable();
        let better = by_set.get(&set).is_none_or(|old| {
            value > old.value
                || value == old.value && order_key(catalog, &order) < order_key(catalog, &old.order)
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
    nodes
}

/// Leaves the `keep` best paths, and those that stay however they look. `nodes` come best first.
fn narrow(catalog: &Catalog, shape: &Shape, nodes: &mut Vec<Node>, keep: usize) {
    let mut leads = leading(catalog);
    let (mut place, mut boots) = (0, 0);
    nodes.retain(|node| {
        let has = shape.needs_boots && shape.shod(catalog, &node.order);
        // Asked of every path: it has to see them all to know which one is the first of an item.
        let first = leads(node);
        let stays = place < keep || first || (has && boots < BOOTS_KEPT);
        boots += usize::from(stays && has);
        place += 1;
        stays
    });
}

pub(crate) fn beam(ctx: &Context, eval: &mut Evaluator, shape: &Shape, pool: &Pool) -> Vec<Node> {
    let mut frontier = vec![Node {
        order: shape.lead.clone(),
        value: 0.0,
    }];
    for level in shape.lead.len()..shape.length().min(DEPTH) {
        let orders = longer(ctx.catalog, shape, pool, &frontier);
        if orders.is_empty() || eval.stopped() {
            break;
        }
        let looks = orders
            .iter()
            .map(|order| screen(ctx, eval, order, pool.rate));
        let (profiles, ready): (Vec<Profile>, Vec<f64>) = looks.unzip();
        let found = values(eval, &profiles);
        frontier = best_orders(ctx.catalog, orders, found);
        let keep = width(level, eval.calls(), ctx.config.budget);
        narrow(ctx.catalog, shape, &mut frontier, keep);
        // Nothing further would be ready before the horizon: it cannot change the value.
        if ready.iter().all(|&at| at > ctx.horizon()) {
            break;
        }
    }
    frontier
}
