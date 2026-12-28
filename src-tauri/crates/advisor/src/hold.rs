//! Holding a recommendation: it changes only when something happened and the new path is clearly
//! better. The next item is held harder than the rest: once a part of it is bought, to the end.

mod head;
mod other;

use crate::catalog::Kind;
use crate::changes::{opened, Open};
use crate::next::{left_to_buy, reached};
use crate::request::{Previous, Request};
use crate::search::{completed, idle, search, Context, Found, Shape};
use crate::timeline::Bag;
use crate::value::memo::Evaluator;
use crate::value::scale::worth_of;
pub(crate) use head::is_same_next;
use head::{headed, lead};
use other::{repaired, second, swapped};

/// Right after a purchase the path stays put for this long, in minutes.
const COOLDOWN: f64 = 20.0 / 60.0;
/// How much better a new path must be: what selling back a part of 500 gold loses, or this share
/// of what the path gains.
const NEEDED_SECONDS: f64 = worth_of(150.0);
const NEEDED_SHARE: f64 = 0.06;
/// The gold goes to the next item now: changing one's mind about it takes more.
const NEXT_SHARE: f64 = 0.08;
/// With all the gold of a target already in parts, this much of the whole gain on top.
const SUNK_SHARE: f64 = 0.5;

/// How many seconds better something has to be to take the place of what was recommended, `gain`
/// being what the new one brings in all.
pub fn needed(gain: f64) -> f64 {
    NEEDED_SECONDS.max(gain * NEEDED_SHARE)
}

pub(crate) struct Decision {
    pub found: Found,
    /// Nothing of what was recommended is another.
    pub kept: bool,
    /// The path stands as it was, with no place of it to be filled again.
    pub settled: bool,
    /// The boots that left the path and those that took their place, the rest standing.
    pub swapped: Option<(u32, u32)>,
    /// What was weighed again.
    pub weighed: Open,
    /// What was to be bought for the next item and still is, while that item is the same.
    pub begun: Vec<u32>,
}

/// The previous order without what is done or no longer fits.
fn adjust(ctx: &Context, shape: &Shape, order: &[u32]) -> Vec<u32> {
    let owned: Vec<u32> = ctx.player.owned.iter().map(|o| o.id).collect();
    // The basic pair is a part of the one in the path, not a pair instead of it.
    let pair =
        |&id: &u32| ctx.catalog.is_boots(id) && ctx.catalog.kind(id) != Some(Kind::BasicBoots);
    let shod = owned.iter().any(pair);
    let done = |id: &u32| owned.contains(id) || shod && ctx.catalog.is_boots(*id);
    let left = order.iter().copied().filter(|id| !done(id)).collect();
    let mut out = Vec::new();
    for id in shape.put_off(ctx.catalog, left) {
        if shape.fits(ctx.catalog, &out, id) {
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
    shape: Shape,
    previous: &Previous,
    request: &Request,
) -> Decision {
    let situation = &request.situation;
    let fitting = adjust(ctx, &shape, &previous.order);
    let just_bought = request
        .last_purchase
        .is_some_and(|at| (0.0..COOLDOWN).contains(&(ctx.player.minute - at)));
    let open = opened(ctx.catalog, &ctx.player, situation, previous);
    let begun = left_to_buy(ctx.catalog, &ctx.player.owned, previous);
    let reached = reached(ctx.catalog, &fitting, &begun);
    // The next item stays while nothing may change it, whatever was finished in the meantime.
    let now = if just_bought { Open::Nothing } else { open };
    let lead = lead(ctx, &fitting, now, reached);
    let agreed = shape.agreed(ctx.catalog, &fitting, lead.len());
    let whole = agreed.len() == fitting.len();
    let (mut adjusted, holds) = repaired(ctx, eval, &shape, situation, &fitting, agreed);
    let same_as_told = adjusted == fitting;
    let swapped = swapped(ctx, &fitting, &adjusted);
    // Or what was sold or given back would leave the path a place short for good. Nothing of what
    // was told is another for one more after it.
    if holds {
        adjusted = completed(ctx, eval, &shape, situation, adjusted);
    }
    let preferred = holds.then_some(adjusted.as_slice());
    let worth = |eval: &mut Evaluator| {
        let found = ctx.exact(eval, std::slice::from_ref(&adjusted));
        found.first().copied().unwrap_or(0.0)
    };
    let keep = |value: f64, idle: f64, runner_up, close| Found {
        order: adjusted.clone(),
        value,
        idle,
        runner_up,
        close,
        rival: None,
    };
    if preferred.is_some() && (just_bought || open == Open::Nothing) {
        let value = worth(eval);
        let idle = idle(ctx, eval);
        return Decision {
            found: keep(value, idle, None, Vec::new()),
            kept: same_as_told,
            settled: whole,
            swapped,
            weighed: Open::Nothing,
            begun,
        };
    }
    let shape = shape.led_by(lead);
    let mut found = search(ctx, eval, &shape, situation, preferred);
    // The next item weighed below is that of the cheapest: the most used one has to share it.
    let next = &found.order;
    let same_next = |path: &[u32]| is_same_next(ctx.catalog, path, next);
    found.rival = found.rival.take().filter(|(path, _)| same_next(&path.0));
    let same = is_same_next(ctx.catalog, &found.order, &adjusted);
    if same {
        // Or the list of the same item would lose what it had of the others.
        let head = adjusted.get(..reached).unwrap_or(&adjusted);
        found = headed(ctx, eval, &shape, situation, head, found);
    }
    let changed = Decision {
        kept: false,
        settled: false,
        swapped: None,
        weighed: if whole && preferred.is_some() {
            open
        } else {
            Open::Everything
        },
        found,
        begun: if same { begun.clone() } else { Vec::new() },
    };
    if preferred.is_none() {
        return changed;
    }
    let old = worth(eval);
    let found = &changed.found;
    let gain = ctx.gain(&found.order, found.value, found.idle);
    let sunk = (invested(ctx, &adjusted) - invested(ctx, &found.order)).max(0.0);
    let share = if same { 0.0 } else { NEXT_SHARE };
    let needed = needed(gain).max(share * gain) + sunk * SUNK_SHARE * gain;
    if found.order != adjusted && found.value - old > needed {
        return changed;
    }
    // What was found instead is still worth telling: it is about as good.
    let instead = Some((found.order.clone(), found.value));
    let others = [instead, found.runner_up.clone()];
    let other = second(ctx, eval, &shape, situation, &adjusted, others);
    Decision {
        found: keep(old, found.idle, other, found.close.clone()),
        kept: same_as_told,
        settled: whole,
        swapped,
        weighed: if whole { open } else { Open::Everything },
        begun,
    }
}
