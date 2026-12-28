//! What adds most to the next of the places filled again, in the fights of its time.

use super::FAR;
use crate::judge::{Held, Scene};
use crate::search::context::Context;
use crate::stage::{scene_weights, Situation};
use crate::timeline::{Bag, Opening, Timeline};
use crate::value::clock::{trimmed, SCENE_CUTOFF};
use crate::value::memo::Evaluator;
use crate::value::profile::SECONDS_PER_SPEED;
use crate::value::scale::worth_of;

/// Minutes after it is ready at which an item is judged, so that what it piles up counts.
const SETTLED: f64 = 5.0;
/// Others judged in every fight, after a look at all of them in the most frequent one.
const SHORT_LIST: usize = 8;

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
pub(super) fn best(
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

    // What it has to be ahead by at this place, for being rarer than the others: it tells which
    // one, and one is taken whatever it comes to.
    let mut held: Vec<u32> = player.owned.iter().map(|one| one.id).collect();
    held.extend_from_slice(before);
    let extra = |id: u32| {
        let speed = ctx.catalog.get(id).map_or(0.0, |item| item.speed);
        let doubt = ctx.handicap.of(ctx.catalog, &held, id);
        speed * SECONDS_PER_SPEED - worth_of(ctx.catalog.price(id)) - doubt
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
