//! A cheap valuing of a path still being built: targets complete on the trip that affords them,
//! gold that fits in their parts counts as that share of the finished item, and gold past the
//! last target counts at a typical rate, so that short paths and dear ones can be compared.

use super::context::Context;
use crate::catalog::Node;
use crate::timeline::Bag;
use crate::value::clock::{trimmed, Point, ANCHORS};
use crate::value::memo::Evaluator;
use crate::value::profile::{stock, Profile, Stock};

/// The anchor each anchor is read at while screening.
const SCREEN_ANCHOR: [usize; ANCHORS] = [0, 0, 2, 3];
/// Only scenes that matter are asked about here.
const SCENE_CUTOFF: f64 = 0.12;
/// Unplanned gold past this counts no more.
const TAIL_GOLD: f64 = 6000.0;

/// The inventory after each completion, the gold it took in total and the minute it is ready.
struct Stages {
    bags: Vec<Bag>,
    cost: Vec<f64>,
    ready: Vec<f64>,
    /// Each target's recipe as the bag stood when it was next in line.
    recipes: Vec<Node>,
}

/// Puts the free pair in `bag` if it has come by `minute` and no boots are there.
fn shoe(ctx: &Context, bag: &mut Bag, minute: f64) {
    let come = ctx.player.awaits_boots(ctx.catalog);
    let Some(at) = come.filter(|&at| at <= minute) else {
        return;
    };
    let shod = bag.slots.iter().any(|slot| ctx.catalog.is_boots(slot.id));
    if let Some(id) = ctx.catalog.basic_boots().filter(|_| !shod) {
        bag.give(id, at);
    }
}

fn stages(ctx: &Context, order: &[u32]) -> Stages {
    let catalog = ctx.catalog;
    let ranged = ctx.player.ranged;
    let mut bag = Bag::from_owned(catalog, &ctx.player.owned);
    let awaited = ctx.player.awaits_boots(catalog);
    shoe(ctx, &mut bag, ctx.player.minute);
    let mut out = Stages {
        bags: vec![bag.clone()],
        cost: Vec::new(),
        ready: Vec::new(),
        recipes: Vec::new(),
    };
    let mut total = 0.0;
    let mut before = ctx.player.minute;
    for &id in order {
        // Boots wait for the free pair they are made from.
        let sold = awaited.filter(|_| catalog.is_boots(id));
        if let Some(at) = sold {
            shoe(ctx, &mut bag, at);
        }
        let mut node = catalog.recipe(id, &bag.ids());
        if !bag.fits(catalog, ctx.player.slots, &node.consumed(), id) {
            if let Some((_, refund)) = bag.sell(catalog, &node.consumed()) {
                total -= refund;
                node = catalog.recipe(id, &bag.ids());
            }
        }
        total += node.missing(catalog);
        let done = ctx
            .visits
            .iter()
            .zip(&ctx.money)
            .find(|(&at, &money)| money >= total && sold.is_none_or(|sold| at >= sold))
            .map_or(f64::INFINITY, |(&at, _)| at);
        // A part that grows is bought first, so its stacks start with the previous target.
        let name = |id: u32| Some(catalog.get(id)?.growth(ranged)?.name.as_str());
        let grows_early = name(id).is_some()
            && catalog
                .get(id)
                .is_some_and(|item| item.from.iter().any(|&part| name(part) == name(id)));
        let since = if grows_early { before } else { done };
        bag.take(catalog, ranged, id, &node.consumed(), since);
        shoe(ctx, &mut bag, done);
        out.bags.push(bag.clone());
        out.cost.push(total);
        out.ready.push(done);
        out.recipes.push(node);
        before = done;
    }
    out
}

/// The profile of `order` and the minute its last target is ready.
pub(crate) fn screen(
    ctx: &Context,
    eval: &mut Evaluator,
    order: &[u32],
    rate: f64,
) -> (Profile, f64) {
    let stages = stages(ctx, order);
    let mut profile = Profile::default();
    let player = &ctx.player;
    // What grows is read once for each anchor: minute by minute, every path with a growing item
    // would ask several times as much, and leave nothing for polishing.
    let mut read: Vec<[Option<Stock>; ANCHORS]> = vec![[None; ANCHORS]; stages.bags.len()];
    for point in &ctx.clock.points {
        // Three of the anchors are enough here: fewer different questions.
        let nearest = point.anchor + usize::from(point.blend >= 0.5);
        let coarse = Point {
            anchor: SCREEN_ANCHOR.get(nearest).copied().unwrap_or(nearest),
            blend: 0.0,
            scenes: trimmed(point.scenes, SCENE_CUTOFF),
            ..*point
        };
        let visit = ctx.visits.iter().rposition(|&at| at <= point.minute);
        let done = stages
            .ready
            .iter()
            .take_while(|&&t| t <= point.minute)
            .count();
        let last = done.checked_sub(1).and_then(|last| stages.cost.get(last));
        let spent = last.copied().unwrap_or(0.0);
        let money = visit.and_then(|visit| ctx.money.get(visit));
        let money = money.copied().unwrap_or(0.0);
        let mut towards = 0.0;
        if let (Some(&next), Some(node), Some(_)) =
            (stages.cost.get(done), stages.recipes.get(done), visit)
        {
            let span = next - spent;
            if span > 0.0 {
                towards = node.placeable(ctx.catalog, (money - spent).max(0.0)) / span;
            }
        }
        for (step, share) in [(done, 1.0 - towards), (done + 1, towards)] {
            let Some(bag) = stages.bags.get(step).filter(|_| share > 0.0) else {
                continue;
            };
            let grows = bag.grows(ctx.catalog, player.ranged);
            let at = if grows { coarse.anchor } else { 0 };
            let Some(known) = read.get_mut(step).and_then(|read| read.get_mut(at)) else {
                continue;
            };
            let held = match *known {
                Some(held) => held,
                None => {
                    let held = bag.held(ctx.catalog, player.lane, player.ranged, point.minute);
                    *known.insert(stock(ctx.catalog, eval, held))
                }
            };
            profile.add(held, &coarse, point.weight * share);
        }
        if done == order.len() && visit.is_some() {
            profile.bonus += point.weight * rate * (money - spent).clamp(0.0, TAIL_GOLD);
        }
    }
    let ready = order.iter().copied().zip(stages.ready.iter().copied());
    profile.doubt = ctx.doubt_of(order, ready);
    let last = stages.ready.last().copied().unwrap_or(ctx.player.minute);
    (profile, last)
}
