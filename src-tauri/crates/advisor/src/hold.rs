//! Holding a recommendation: it changes only when something happened and the new path is clearly
//! better, and gold already put into parts counts for finishing what was started.

use crate::changes::something_happened;
use crate::request::{Previous, Request};
use crate::search::{idle, search, Context, Found, Shape};
use crate::timeline::Bag;
use crate::value::memo::Evaluator;
use crate::value::scale::worth_of;

/// Right after a purchase the path stays put for this long, in minutes.
const COOLDOWN: f64 = 20.0 / 60.0;
/// How much better a new path must be: what selling back a part of 500 gold loses, or this share
/// of what the path gains.
const NEEDED_SECONDS: f64 = worth_of(150.0);
const NEEDED_SHARE: f64 = 0.06;
/// With all the gold of a target already in parts, this much of the whole gain on top.
const SUNK_SHARE: f64 = 0.5;

pub(crate) struct Decision {
    pub found: Found,
    pub kept: bool,
    /// A search ran, so the state of the match was weighed again.
    pub searched: bool,
}

/// The previous order without what is done or no longer fits.
fn adjust(ctx: &Context, shape: &Shape, order: &[u32]) -> Vec<u32> {
    let owned: Vec<u32> = ctx.player.owned.iter().map(|o| o.id).collect();
    let shod = owned.iter().any(|&id| ctx.catalog.is_boots(id));
    let mut out = Vec::new();
    for &id in order {
        let done = owned.contains(&id) || shod && ctx.catalog.is_boots(id);
        if !done && shape.allows(ctx.catalog, &out, id) {
            out.push(id);
        }
    }
    out
}

/// The share of the price already in the bag, for the most advanced of the first two targets.
fn invested(ctx: &Context, order: &[u32]) -> f64 {
    let owned = Bag::from_owned(ctx.catalog, &ctx.player.owned).ids();
    order
        .iter()
        .take(2)
        .map(|&id| {
            let price = ctx.catalog.price(id).max(1.0);
            1.0 - ctx.catalog.recipe(id, &owned).missing(ctx.catalog) / price
        })
        .fold(0.0, f64::max)
}

pub(crate) fn decide(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    previous: &Previous,
    request: &Request,
) -> Decision {
    let situation = &request.situation;
    let adjusted = adjust(ctx, shape, &previous.order);
    let just_bought = request
        .last_purchase
        .is_some_and(|at| (0.0..COOLDOWN).contains(&(ctx.player.minute - at)));
    let quiet = !something_happened(ctx.catalog, &ctx.player, situation, previous);
    let preferred = (!adjusted.is_empty()).then_some(adjusted.as_slice());
    let worth = |eval: &mut Evaluator| {
        let found = ctx.exact(eval, std::slice::from_ref(&adjusted));
        found.first().copied().unwrap_or(0.0)
    };
    let keep = |value: f64, idle: f64| Found {
        order: adjusted.clone(),
        value,
        idle,
        runner_up: None,
    };
    if preferred.is_some() && (just_bought || quiet) {
        let value = worth(eval);
        let idle = idle(ctx, eval);
        return Decision {
            found: keep(value, idle),
            kept: true,
            searched: false,
        };
    }
    let found = search(ctx, eval, shape, situation, preferred);
    let changed = Decision {
        kept: false,
        searched: true,
        found,
    };
    if preferred.is_none() {
        return changed;
    }
    let old = worth(eval);
    let found = &changed.found;
    let gain = (found.value - found.idle).max(0.0);
    let sunk = (invested(ctx, &adjusted) - invested(ctx, &found.order)).max(0.0);
    let needed = NEEDED_SECONDS.max(gain * NEEDED_SHARE) + sunk * SUNK_SHARE * gain;
    if found.order != adjusted && found.value - old > needed {
        return changed;
    }
    Decision {
        found: keep(old, found.idle),
        kept: true,
        searched: true,
    }
}
