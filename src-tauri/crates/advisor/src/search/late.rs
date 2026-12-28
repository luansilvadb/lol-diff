//! The places a path does not get to in the minutes it is valued at. Nothing there is worth
//! anything to the search, so what it left in them says nothing: each is filled again, one after
//! the other, by what adds most to what will be held by then, in the fights of that time.

use super::context::Context;
use super::shape::Shape;
use super::{steady, Found};
use crate::catalog::Kind;
use crate::judge::{Held, Scene};
use crate::stage::{scene_weights, Situation};
use crate::timeline::{Bag, Opening, Timeline};
use crate::value::clock::{trimmed, SCENE_CUTOFF};
use crate::value::memo::Evaluator;
use crate::value::profile::SECONDS_PER_SPEED;
use crate::value::scale::worth_of;

/// How far past now a path is followed to know when its last places come.
pub(crate) const FAR: f64 = 60.0;
/// Minutes after it is ready at which an item is judged, so that what it piles up counts.
const SETTLED: f64 = 5.0;
/// Others judged in every fight, after a look at all of them in the most frequent one.
const SHORT_LIST: usize = 8;

/// How many targets at the start of `order` stay: up to the last one that is ready in the minutes
/// valued or has a part in the bag, and the next item whatever it is.
fn stays(ctx: &Context, order: &[u32]) -> usize {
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

/// What is held a while after `id`, bought at `ready`, joins `bag`.
fn joined(ctx: &Context, bag: &Bag, id: u32, ready: f64) -> Held {
    let (catalog, player) = (ctx.catalog, &ctx.player);
    let mut bag = bag.clone();
    let used = catalog.recipe(id, &bag.ids()).consumed();
    if !bag.fits(catalog, player.slots, &used, id) {
        bag.sell(catalog, &used);
    }
    let used = catalog.recipe(id, &bag.ids()).consumed();
    bag.take(catalog, player.ranged, id, &used, ready);
    bag.held(catalog, player.lane, player.ranged, ready + SETTLED)
}

/// The bag `before` leaves, and when the next place is ready: the same minute for all of `others`,
/// so that they meet the same, that of one of a middling price.
fn moment(ctx: &Context, before: &[u32], others: &[u32]) -> Option<(Bag, f64)> {
    let catalog = ctx.catalog;
    let mut by_price = others.to_vec();
    by_price.sort_by(|&a, &b| {
        catalog
            .price(a)
            .total_cmp(&catalog.price(b))
            .then(a.cmp(&b))
    });
    let middling = *by_price.get(by_price.len() / 2)?;
    let until = ctx.player.minute + FAR;
    let run = |order: &[u32], until| {
        let opening = Opening::At(ctx.first_visit);
        Timeline::run(catalog, &ctx.player, order, opening, until)
    };
    let path = run(&[before, &[middling]].concat(), until);
    let ready = path.completions().iter().find(|(id, _)| *id == middling);
    let ready = ready.map_or(until, |&(_, at)| at);
    Some((run(before, ready).last_bag()?.clone(), ready))
}

/// What adds most to what is held after `before`, its price counted as what that gold usually
/// brings, as the "?" card weighs what would take the place of an item.
fn best(
    ctx: &Context,
    eval: &mut Evaluator,
    situation: &Situation,
    before: &[u32],
    others: &[u32],
) -> Option<u32> {
    let (bag, ready) = moment(ctx, before, others)?;
    let (at, player) = (ready + SETTLED, &ctx.player);
    let weights = scene_weights(player.lane, player.minute, situation, at);
    let weights = trimmed(weights, SCENE_CUTOFF);
    let often: f64 = weights.iter().sum();
    let mut scenes: Vec<(Scene, f64)> = Scene::ALL.into_iter().zip(weights).collect();
    scenes.retain(|(_, weight)| *weight > 0.0);
    scenes.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (&(main, weight), rest) = scenes.split_first()?;

    let extra = |id: u32| {
        let speed = ctx.catalog.get(id).map_or(0.0, |item| item.speed);
        speed * SECONDS_PER_SPEED - worth_of(ctx.catalog.price(id))
    };
    let base = bag.held(ctx.catalog, player.lane, player.ranged, at);
    let with = |&id: &u32| (id, joined(ctx, &bag, id, ready));
    let all: Vec<(u32, Held)> = others.iter().map(with).collect();
    let helds = std::iter::once(&base).chain(all.iter().map(|(_, held)| held));
    let asked: Vec<(&Held, Scene)> = helds.map(|held| (held, main)).collect();
    let margins = eval.margins(&asked, at);
    let (&none, margins) = margins.split_first()?;
    let mut looked: Vec<(f64, f64, u32, Held)> = all
        .into_iter()
        .zip(margins)
        .map(|((id, held), &margin)| {
            let (gain, more) = (margin - none, extra(id));
            (gain * often + more, gain * weight + more, id, held)
        })
        .collect();
    looked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
    looked.truncate(SHORT_LIST);

    for &(scene, weight) in rest {
        let helds = std::iter::once(&base).chain(looked.iter().map(|one| &one.3));
        let asked: Vec<(&Held, Scene)> = helds.map(|held| (held, scene)).collect();
        let margins = eval.margins(&asked, at);
        let (&none, margins) = margins.split_first()?;
        for (one, &margin) in looked.iter_mut().zip(margins) {
            one.1 += (margin - none) * weight;
        }
    }
    let top = looked
        .iter()
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.2.cmp(&a.2)));
    top.map(|one| one.2)
}

/// Whether the last of `path` is ready in the minutes valued.
fn soon(ctx: &Context, path: &[u32]) -> bool {
    let timeline = ctx.timeline(path, Opening::At(ctx.first_visit));
    let done = timeline.completions();
    path.last()
        .is_some_and(|&id| done.iter().any(|&(one, _)| one == id))
}

/// `order` with what comes after its first `kept` targets chosen again. Boots keep their places,
/// and nothing is taken that would be ready in the minutes valued: what fits there stays as it is.
fn filled(
    (ctx, real): (&Context, &Context),
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    (order, kept): (&[u32], usize),
) -> Vec<u32> {
    let (settled, open) = order.split_at(kept.min(order.len()));
    let mut out = settled.to_vec();
    for (at, &was) in open.iter().enumerate() {
        if ctx.catalog.is_boots(was) || eval.stopped() {
            out.push(was);
            continue;
        }
        // Boots that come later stay where they are: what is chosen has to go with them.
        let later = open.get(at + 1..).unwrap_or_default().iter().copied();
        let boots: Vec<u32> = later.filter(|&id| ctx.catalog.is_boots(id)).collect();
        let fits = |id: u32| shape.valid(ctx.catalog, &[out.as_slice(), &[id], &boots].concat());
        let past = |&id: &u32| fits(id) && !soon(real, &[out.as_slice(), &[id]].concat());
        let others: Vec<u32> = shape.items.iter().copied().filter(past).collect();
        let next = best(ctx, eval, situation, &out, &others);
        let next = next.or_else(|| Some(was).filter(|&id| fits(id)));
        out.extend(next);
    }
    out
}

/// Fills again the places of `found` that the minutes valued do not reach.
pub(crate) fn late(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    found: &mut Found,
) {
    let kept = stays(ctx, &found.order);
    if kept >= found.order.len() {
        return;
    }
    // In the match as it usually is by now, as the search chooses what to go for.
    let usual = steady::usual(ctx);
    let level = (usual != 1.0).then(|| ctx.with_gold(usual));
    let mut calm = eval.usual();
    let order = {
        let ctxs = (level.as_ref().unwrap_or(ctx), ctx);
        let eval = calm.as_mut().unwrap_or(eval);
        filled(ctxs, eval, shape, situation, (&found.order, kept))
    };
    eval.count(calm.map_or(0, |calm| calm.calls()));
    if order != found.order {
        // A part of the first of them may be bought within the minutes valued.
        let value = ctx.exact(eval, std::slice::from_ref(&order));
        found.value = value.first().copied().unwrap_or(found.value);
        found.order = order;
    }
}
