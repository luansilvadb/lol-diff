//! What to buy on this trip: what helps most until the next one, along the recommended path.

mod trips;

use serde::{Deserialize, Serialize};

use crate::catalog::Kind;
use crate::search::Context;
use crate::timeline::Bag;
use crate::value::memo::Evaluator;
use crate::value::scale::worth_of;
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

/// Targets whose parts may be bought now.
const REACH: usize = 3;
/// A buy may cost the path this much at most: rounding, not a setback.
const PATH_TOLERANCE: f64 = worth_of(12.0);
/// Pieces of a later target that give less than this now are not bought ahead.
const WORTHLESS: f64 = worth_of(6.0);
const MOST_BUYS: usize = 6;

/// Targets and parts within reach that the gold covers, each with whether it belongs to the
/// target being built.
fn options(ctx: &Context, order: &[u32], trip: &Trip) -> Vec<(u32, bool)> {
    let catalog = ctx.catalog;
    let ids = trip.bag.ids();
    let shod = ids.iter().any(|&id| catalog.is_boots(id));
    let pending = order
        .iter()
        .filter(|&&id| !(trip.bag.has(id) || shod && catalog.kind(id) == Some(Kind::BasicBoots)));
    let mut out: Vec<(u32, bool)> = Vec::new();
    for (place, &target) in pending.take(REACH).enumerate() {
        let node = catalog.recipe(target, &ids);
        let mut nodes = vec![&node];
        node.parts(&mut nodes);
        for node in nodes {
            let affordable = node.missing(catalog) <= trip.left + 1e-9;
            if affordable && !out.iter().any(|&(id, _)| id == node.id) {
                out.push((node.id, place == 0));
            }
        }
    }
    out
}

/// Buys one thing at a time, always the one that helps the next fights most.
pub(crate) fn shop(ctx: &Context, eval: &mut Evaluator, order: &[u32]) -> Shop {
    let mut basket: Vec<u32> = Vec::new();
    let Some(mut state) = trips(ctx, eval, order, &[basket.clone()]).pop() else {
        return Shop::default();
    };
    for _ in 0..MOST_BUYS {
        if eval.stopped() {
            break;
        }
        let options = options(ctx, order, &state);
        let baskets: Vec<Vec<u32>> = options
            .iter()
            .map(|&(id, _)| basket.iter().copied().chain([id]).collect())
            .collect();
        let tried = trips(ctx, eval, order, &baskets);
        let best = options
            .into_iter()
            .zip(tried)
            .filter(|((_, current), trip)| {
                trip.bag != state.bag
                    && trip.path >= state.path - PATH_TOLERANCE
                    && (*current || trip.near - state.near > WORTHLESS)
            })
            // Most help now; then the one that puts more gold to work.
            .max_by(|(a, x), (b, y)| {
                x.near
                    .total_cmp(&y.near)
                    .then(y.left.total_cmp(&x.left))
                    .then(b.0.cmp(&a.0))
            });
        let Some(((id, _), trip)) = best else {
            break;
        };
        basket.push(id);
        state = trip;
    }
    let mut before = Bag::from_owned(ctx.catalog, &ctx.player.owned).ids();
    let after = state.bag.ids();
    let mut bought: Vec<u32> = after
        .into_iter()
        .filter(|id| match before.iter().position(|b| b == id) {
            Some(at) => {
                before.swap_remove(at);
                false
            }
            None => true,
        })
        .collect();
    bought.sort_by_key(|id| basket.iter().position(|b| b == id));
    Shop {
        save: bought.is_empty(),
        buy: bought,
        sell: state.sold,
        cost: ctx.player.gold - state.left,
        left: state.left,
    }
}
