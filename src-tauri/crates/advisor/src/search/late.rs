//! The places a path does not get to in the minutes it is valued at. Nothing there is worth
//! anything to the search, so what it left in them says nothing: each is filled again, one after
//! the other, by what adds most to what will be held by then, in the fights of that time.

mod best;
mod room;

use super::context::Context;
use super::shape::Shape;
use super::{steady, Found};
use crate::catalog::Kind;
use crate::stage::Situation;
use crate::timeline::{Bag, Opening};
use crate::value::memo::Evaluator;
use best::best;
pub(crate) use room::completed;

/// How far past now a path is followed to know when its last places come.
pub(crate) const FAR: f64 = 60.0;

/// How many targets at the start of `order` stay: up to the last one that is ready in the minutes
/// valued or has a part in the bag, and the next item whatever it is.
pub(super) fn stays(ctx: &Context, order: &[u32]) -> usize {
    let catalog = ctx.catalog;
    let timeline = ctx.timeline(order, Opening::At(ctx.first_visit));
    let owned = Bag::from_owned(catalog, &ctx.player.owned).ids();
    let done = |id: u32| timeline.completions().iter().any(|&(one, _)| one == id);
    let begun = |id: u32| !catalog.recipe(id, &owned).consumed().is_empty();
    let basic = |id: u32| catalog.kind(id) == Some(Kind::BasicBoots);
    let next = order.iter().position(|&id| !basic(id));
    let last = order.iter().rposition(|&id| done(id) || begun(id));
    next.max(last).map_or(0, |at| at + 1)
}

/// Whether the last of `path` is ready in the minutes valued.
fn soon(ctx: &Context, path: &[u32]) -> bool {
    let timeline = ctx.timeline(path, Opening::At(ctx.first_visit));
    let done = timeline.completions();
    path.last()
        .is_some_and(|&id| done.iter().any(|&(one, _)| one == id))
}

/// Whether `order` is another path than `kept`: not only in the places filled again, where what a
/// search left says nothing.
pub(crate) fn differs(ctx: &Context, order: &[u32], kept: &[u32]) -> bool {
    let valued = stays(ctx, kept);
    order.get(..valued) != kept.get(..valued)
}

/// What each of `tied` has that nothing told before it does, as far as the match gets along it:
/// the rest of a path says nothing. Only what is new is kept, so that whoever asks why not
/// something else is told all there is as good, and nothing twice. `told` is what the answer shows,
/// with its last places filled: what a search had there is gone by then.
pub(crate) fn alternatives(ctx: &Context, told: &[&[u32]], tied: &[Vec<u32>]) -> Vec<Vec<u32>> {
    let mut seen: Vec<u32> = told.concat();
    let mut out = Vec::new();
    for order in tied {
        let reached = order.get(..stays(ctx, order)).unwrap_or(order);
        let news = |id: &u32| !seen.contains(id) && ctx.catalog.kind(*id) != Some(Kind::BasicBoots);
        if reached.iter().any(news) {
            seen.extend(reached);
            out.push(reached.to_vec());
        }
    }
    out
}

/// `order` with what comes after its first `kept` targets chosen again. Boots keep their places,
/// and nothing is taken that would be ready in the minutes valued: what fits there stays as it is.
/// It is never shorter than `order`: where nothing else may be had, what was there stays.
fn filled(
    (ctx, real): (&Context, &Context),
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    (order, kept): (&[u32], usize),
) -> Vec<u32> {
    let (settled, open) = order.split_at(kept.min(order.len()));
    // What stays met places and company when it was chosen. A purchase off the path may have
    // turned them against it since, which asks nothing of the places filled again.
    let shape = shape.clone().led_by(settled.to_vec());
    let mut out = settled.to_vec();
    for (at, &was) in open.iter().enumerate() {
        if ctx.catalog.is_boots(was) || eval.stopped() {
            out.push(was);
            continue;
        }
        // Boots that come later stay where they are: what is chosen has to go with them, unless
        // they already go with nothing that is there.
        let later = open.get(at + 1..).unwrap_or_default().iter().copied();
        let boots: Vec<u32> = later.filter(|&id| ctx.catalog.is_boots(id)).collect();
        let fits = |id: u32| {
            let with = [out.as_slice(), &[id]].concat();
            let held = |&pair: &u32| shape.fits(ctx.catalog, &with, pair);
            let goes = |&pair: &u32| shape.wears(&with, pair) || !shape.wears(&out, pair);
            shape.valid(ctx.catalog, &with) && boots.iter().all(|pair| held(pair) && goes(pair))
        };
        let past = |&id: &u32| fits(id) && !soon(real, &[out.as_slice(), &[id]].concat());
        let others: Vec<u32> = shape.items.iter().copied().filter(past).collect();
        let next = best(ctx, eval, situation, &out, &others);
        let next = next.or_else(|| Some(was).filter(|&id| shape.fits(ctx.catalog, &out, id)));
        out.extend(next);
    }
    // What was kept for one place may have been taken for an earlier one.
    if out.len() < order.len() {
        return order.to_vec();
    }
    out
}

/// Fills again the places of `found` and of its second path that the minutes valued do not reach.
pub(crate) fn late(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    found: &mut Found,
) {
    let path = (&mut found.order, &mut found.value);
    refill(ctx, eval, shape, situation, path);
    second(ctx, eval, shape, situation, found);
}

/// `late` for the second path of `found`. One that is not another path than the first, before and
/// after that, is none.
pub(super) fn second(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    found: &mut Found,
) {
    let main = &found.order;
    let second = found.runner_up.take();
    let second = second.filter(|(order, _)| differs(ctx, order, main));
    found.runner_up = second.and_then(|(mut order, mut value)| {
        refill(ctx, eval, shape, situation, (&mut order, &mut value));
        differs(ctx, &order, main).then_some((order, value))
    });
}

/// `late` for one path and what it is worth.
pub(super) fn refill(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    (path, worth): (&mut Vec<u32>, &mut f64),
) {
    let kept = stays(ctx, path);
    if kept >= path.len() {
        return;
    }
    // In the match as it usually is by now, as the search chooses what to go for.
    let usual = steady::usual(ctx);
    let level = (usual != 1.0).then(|| ctx.with_gold(usual));
    let mut calm = eval.usual();
    let order = {
        let ctxs = (level.as_ref().unwrap_or(ctx), ctx);
        let eval = calm.as_mut().unwrap_or(eval);
        filled(ctxs, eval, shape, situation, (path, kept))
    };
    eval.count(calm.map_or(0, |calm| calm.calls()));
    if order != *path {
        // A part of the first of them may be bought within the minutes valued.
        let value = ctx.exact(eval, std::slice::from_ref(&order));
        *worth = value.first().copied().unwrap_or(*worth);
        *path = order;
    }
}
