//! Which of two paths as good as each other to tell: the one that starts cheapest, or the one most
//! players go by. The second only takes the place of the first when, both finished by the same
//! steps, it gives up nothing for being the more used.

use super::context::Context;
use super::late::{refill, second, stays, FAR};
use super::pick::{order_key, Valued, TIE_SHARE};
use super::shape::Shape;
use super::Found;
use crate::catalog::Kind;
use crate::margin::ITEM_MARGIN;
use crate::stage::Situation;
use crate::timeline::{Opening, Timeline};
use crate::value::memo::Evaluator;

/// Paths whose discounts are no further apart are used about alike: what an item made four times
/// for each five of the most made one has to prove, ln(5 / 4) of the margin.
const ALIKE_SECONDS: f64 = ITEM_MARGIN * 0.2231;

/// How many finished items of `order` the minutes valued get to.
fn reached(ctx: &Context, order: &[u32]) -> usize {
    let got = order.get(..stays(ctx, order)).unwrap_or(order);
    let finished = |&&id: &&u32| ctx.catalog.kind(id) == Some(Kind::Finished);
    got.iter().filter(finished).count()
}

/// The discount of the first `places` finished items of `order` and of its boots, each at the place
/// it is bought in. How long each is held is left out: by that, the later ones would hardly count.
fn rarity(ctx: &Context, order: &[u32], places: usize) -> f64 {
    let costs = ctx.handicap.each(ctx.catalog, &ctx.player.owned, order);
    let mut finished = 0;
    let counted = costs.into_iter().filter(|&(id, _)| {
        finished += usize::from(ctx.catalog.kind(id) == Some(Kind::Finished));
        ctx.catalog.is_boots(id) || finished <= places
    });
    counted.map(|(_, cost)| cost).sum()
}

/// The one of `close` that starts cheapest.
pub(super) fn cheapest<'a>(ctx: &Context, close: &[&'a Valued]) -> Option<&'a Valued> {
    let all = close.iter().copied();
    all.min_by_key(|v| order_key(ctx.catalog, &v.0))
}

/// The most used of `close`, counted as the margin counts it. Of those used about alike, as all are
/// where nothing was counted, the one that starts cheapest.
pub(super) fn most_used<'a>(ctx: &Context, close: &[&'a Valued]) -> Option<&'a Valued> {
    // What a path does not get to is chosen again (`late`): all are compared as far as the one
    // that gets least far, or the shorter would have less held against it.
    let places = close.iter().map(|v| reached(ctx, &v.0)).min()?;
    let rare = close.iter().map(|&v| (v, rarity(ctx, &v.0, places)));
    let rare: Vec<(&Valued, f64)> = rare.collect();
    let least = rare.iter().fold(f64::INFINITY, |a, one| a.min(one.1));
    let alike = rare.iter().filter(|one| one.1 <= least + ALIKE_SECONDS);
    let alike: Vec<&Valued> = alike.map(|one| one.0).collect();
    cheapest(ctx, &alike)
}

/// The minute the finished boots of `order` are ready, however late that is.
fn boots_at(ctx: &Context, order: &[u32]) -> f64 {
    let opening = Opening::At(ctx.first_visit);
    let until = ctx.player.minute + FAR;
    let timeline = Timeline::run(ctx.catalog, &ctx.player, order, opening, until);
    let pair = |one: &&(u32, f64)| ctx.catalog.kind(one.0) == Some(Kind::Boots);
    let ready = timeline.completions().iter().find(pair);
    ready.map_or(f64::INFINITY, |one| one.1)
}

/// Whether `rival` gives up nothing that `found` has: no more of the fights than a tie does, its
/// boots no later, and nothing that answers the enemies.
fn gives_up_nothing(ctx: &Context, found: &Found, (order, value): &Valued) -> bool {
    let least = ctx.gain(&found.order, found.value, found.idle) * (1.0 - TIE_SHARE);
    let mut answers = found.order.iter();
    ctx.gain(order, *value, found.idle) >= least
        && answers.all(|id| !ctx.handicap.answers.contains(id) || order.contains(id))
        && boots_at(ctx, order) <= boots_at(ctx, &found.order)
}

/// Finishes the path found, and the most used one that ties with it, by the same steps, and tells
/// whichever of them stands. `filled`: whether the places the minutes valued do not reach are chosen
/// again, which a recommendation that stays and a sketch do without.
pub(crate) fn finish(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    found: &mut Found,
    filled: bool,
) {
    let rival = found.rival.take();
    if filled {
        let path = (&mut found.order, &mut found.value);
        refill(ctx, eval, shape, situation, path);
    }
    if let Some((mut rival, runner_up)) = rival {
        if filled {
            refill(ctx, eval, shape, situation, (&mut rival.0, &mut rival.1));
        }
        if gives_up_nothing(ctx, found, &rival) {
            (found.order, found.value) = rival;
            found.runner_up = runner_up;
        }
    }
    if filled {
        second(ctx, eval, shape, situation, found);
    }
}
