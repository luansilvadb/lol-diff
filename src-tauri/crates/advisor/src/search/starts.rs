//! The paths that polishing starts from.

use std::collections::BTreeMap;

use super::context::Context;
use super::shape::Shape;

/// Best paths polished, of different items.
const STARTS: usize = 3;
/// Places near the front where the basic pair is tried.
const EARLY: usize = 2;

/// `order` with the basic pair at each of the first places, ahead of its own boots.
pub(super) fn eased(ctx: &Context, shape: &Shape, order: &[u32]) -> Vec<Vec<u32>> {
    let boots = order.iter().position(|&id| ctx.catalog.is_boots(id));
    let (Some(basic), Some(boots)) = (shape.basic, boots) else {
        return Vec::new();
    };
    let with = |at: usize| {
        let mut early = order.to_vec();
        early.insert(at, basic);
        early
    };
    let all = (0..boots.min(EARLY)).map(with);
    all.filter(|order| shape.valid(ctx.catalog, order))
        .collect()
}

/// The best paths of different items, and the best one with its boots in time if none is.
pub(super) fn starts(
    ctx: &Context,
    shape: &Shape,
    seen: &BTreeMap<Vec<u32>, f64>,
) -> Vec<(Vec<u32>, f64)> {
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
