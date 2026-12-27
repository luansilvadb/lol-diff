//! What to buy on this trip: what helps most until the next one, along the recommended path.

mod list;
mod trips;

use serde::{Deserialize, Serialize};

use crate::catalog::Kind;
use crate::search::Context;
use crate::value::memo::Evaluator;
use crate::value::scale::worth_of;
use list::{is_all, is_for, joined};
pub(crate) use list::{left_to_buy, reached};
use trips::{trips, Trip};

/// The trip to the shop. A part that a bigger buy uses up is not listed apart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shop {
    pub buy: Vec<u32>,
    pub sell: Vec<u32>,
    /// Gold the trip takes, after what selling gives back.
    pub cost: f64,
    pub left: f64,
    /// Nothing here is worth buying yet.
    pub save: bool,
}

/// A buy may cost the path this much at most: rounding, not a setback.
const PATH_TOLERANCE: f64 = worth_of(12.0);
const MOST_BUYS: usize = 6;

/// The first target not in the bag yet and its parts, as far as the gold covers them. Nothing of the
/// targets after it: with a little more gold it would give way to a part of this one.
fn options(ctx: &Context, order: &[u32], trip: &Trip) -> Vec<u32> {
    let catalog = ctx.catalog;
    let ids = trip.bag.ids();
    let shod = ids.iter().any(|&id| catalog.is_boots(id));
    // Boots that are not sold yet are passed over, as the path does.
    let barred = !shod && ctx.player.awaits_boots(catalog).is_some();
    let closed = |id: u32| match catalog.kind(id) {
        Some(Kind::BasicBoots) => shod || barred,
        _ => barred && catalog.is_boots(id),
    };
    let mut pending = order
        .iter()
        .filter(|&&id| !(trip.bag.has(id) || closed(id)));
    let Some(&target) = pending.next() else {
        return Vec::new();
    };
    let node = catalog.recipe(target, &ids);
    let mut nodes = vec![&node];
    node.parts(&mut nodes);
    let mut out: Vec<u32> = Vec::new();
    for node in nodes {
        if node.missing(catalog) <= trip.left + 1e-9 && !out.contains(&node.id) {
            out.push(node.id);
        }
    }
    out
}

/// Buys one thing at a time, always the one that helps the next fights most. `begun`: what was to
/// be bought with less gold, which stays: more of it only adds to the list, or joins what is there.
pub(crate) fn shop(ctx: &Context, eval: &mut Evaluator, order: &[u32], begun: &[u32]) -> Shop {
    let mut list: Vec<u32> = Vec::new();
    let Some(mut state) = trips(ctx, eval, order, &[list.clone()]).pop() else {
        return Shop::default();
    };
    for &id in begun {
        if is_for(ctx.catalog, order, id) {
            let more = joined(ctx.catalog, &list, &state.bag, id);
            let trip = trips(ctx, eval, order, std::slice::from_ref(&more)).pop();
            if let Some(trip) = trip.filter(|trip| is_all(&more, &trip.bag)) {
                (list, state) = (more, trip);
            }
        }
    }
    for _ in 0..MOST_BUYS {
        if eval.stopped() {
            break;
        }
        let options = options(ctx, order, &state);
        let more = |&id: &u32| joined(ctx.catalog, &list, &state.bag, id);
        let lists: Vec<Vec<u32>> = options.iter().map(more).collect();
        let tried = trips(ctx, eval, order, &lists);
        let best = options
            .into_iter()
            .zip(lists.into_iter().zip(tried))
            .filter(|(_, (list, trip))| {
                is_all(list, &trip.bag) && trip.path >= state.path - PATH_TOLERANCE
            })
            // Most help now; then the one that puts more gold to work.
            .max_by(|(a, (_, x)), (b, (_, y))| {
                x.near
                    .total_cmp(&y.near)
                    .then(y.left.total_cmp(&x.left))
                    .then(b.cmp(a))
            });
        let Some((_, best)) = best else {
            break;
        };
        (list, state) = best;
    }
    Shop {
        save: list.is_empty(),
        buy: list,
        sell: state.sold,
        cost: ctx.player.gold - state.left,
        left: state.left,
    }
}
