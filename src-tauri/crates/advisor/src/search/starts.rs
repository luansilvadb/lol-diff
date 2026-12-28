//! The paths that polishing starts from.

use std::collections::BTreeMap;

use super::beam::{first_item, FIRST_KEPT};
use super::context::Context;
use super::prune::Pool;
use super::shape::Shape;
use crate::catalog::Kind;
use crate::value::memo::Evaluator;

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

/// `order` with its finished boots in each of the places ahead of theirs, when the basic pair is
/// on the way to them or in the bag already.
fn hastened(ctx: &Context, shape: &Shape, order: &[u32]) -> Vec<Vec<u32>> {
    let basic = |id: u32| ctx.catalog.kind(id) == Some(Kind::BasicBoots);
    let pair = |&id: &u32| ctx.catalog.kind(id) == Some(Kind::Boots);
    let held = ctx.player.owned.iter().any(|one| basic(one.id));
    let on_the_way = order.iter().position(|&id| basic(id)).map(|at| at + 1);
    let (Some(from), Some(pair)) = (
        on_the_way.or(held.then_some(0)),
        order.iter().position(pair),
    ) else {
        return Vec::new();
    };
    let to = |at: usize| {
        let mut sooner = order.to_vec();
        let boots = sooner.remove(pair);
        sooner.insert(at, boots);
        sooner
    };
    let all = (from..pair).map(to);
    all.filter(|order| shape.valid(ctx.catalog, order))
        .collect()
}

/// The chosen path, or the same with its finished boots sooner when that is worth more. The basic
/// pair takes a place of its own and may leave them last, past those where small changes are tried,
/// and a tie asks how cheap or how used a path is: neither asks when to finish them.
pub(super) fn sooner_boots(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    chosen: (Vec<u32>, f64),
) -> (Vec<u32>, f64) {
    let sooner = hastened(ctx, shape, &chosen.0);
    let values = ctx.exact(eval, &sooner);
    let all = sooner.into_iter().zip(values);
    all.fold(
        chosen,
        |best, one| {
            if one.1 > best.1 + 1e-9 {
                one
            } else {
                best
            }
        },
    )
}

/// `order` with each of the other items going first, and all the rest as it was. The beam judges a
/// first item by half a path, and drops some that would lead to one as good as the best.
pub(super) fn fronts(ctx: &Context, shape: &Shape, pool: &Pool, order: &[u32]) -> Vec<Vec<u32>> {
    let first = first_item(ctx.catalog, order);
    let place = order.iter().position(|&id| Some(id) == first).unwrap_or(0);
    let led_by = |&id: &u32| {
        let mut led: Vec<u32> = order.iter().copied().filter(|&other| other != id).collect();
        led.insert(place, id);
        led.truncate(order.len());
        led
    };
    let others = pool.items.iter().filter(|&&id| Some(id) != first);
    let all = others.map(led_by).filter(|led| shape.begins(led));
    let all = all.map(|led| shape.arranged(ctx.catalog, led));
    all.filter(|led| led.len() == order.len()).collect()
}

/// The best path of each of the best first items, and the best one with its boots in time if none
/// is.
pub(super) fn starts(
    ctx: &Context,
    shape: &Shape,
    seen: &BTreeMap<Vec<u32>, f64>,
) -> Vec<(Vec<u32>, f64)> {
    let mut ranked: Vec<(&Vec<u32>, &f64)> = seen.iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let mut begun: Vec<Option<u32>> = Vec::new();
    let mut out = Vec::new();
    for &(order, &value) in &ranked {
        let first = first_item(ctx.catalog, order);
        if !begun.contains(&first) {
            begun.push(first);
            out.push((order.clone(), value));
        }
        if out.len() == FIRST_KEPT {
            break;
        }
    }
    if !out.iter().any(|(order, _)| shape.shod(ctx.catalog, order)) {
        let shod = ranked.iter().find(|(o, _)| shape.shod(ctx.catalog, o));
        out.extend(shod.map(|&(order, &value)| (order.clone(), value)));
    }
    out
}
