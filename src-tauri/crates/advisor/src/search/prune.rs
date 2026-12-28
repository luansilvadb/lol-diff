//! The cut of candidates by what each gives on its own, without losing what is only good in
//! company: penetration and multipliers are also measured on top of a strong core.

use std::collections::BTreeMap;

use super::context::Context;
use super::shape::Shape;
use crate::stage::{scene_weights, Situation};
use crate::timeline::Bag;
use crate::value::clock::{trimmed, Point};
use crate::value::memo::Evaluator;
use crate::value::profile::{stock, values, Profile};

/// When an item is tried alone and when on top of a core, as anchors: by the time there is a core
/// the match is that much older.
const ALONE: usize = 1;
const JOINED: usize = 2;
/// Items of the core the others are tried on top of.
const CORE: usize = 3;
/// Share of the typical gain per gold that gold still unplanned is expected to bring.
const TAIL_SHARE: f64 = 0.5;

pub(crate) struct Pool {
    pub items: Vec<u32>,
    pub boots: Vec<u32>,
    /// What each candidate gives on its own, in seconds, with no discount in it.
    pub worth: BTreeMap<u32, f64>,
    /// Seconds a piece of gold not yet planned is expected to bring.
    pub rate: f64,
}

/// The value of holding what is owned plus `extra`, all bought now, at one of the anchors.
fn instant(
    ctx: &Context,
    eval: &mut Evaluator,
    situation: &Situation,
    extra: &[u32],
    anchor: usize,
) -> Profile {
    let now = ctx.player.minute;
    let mut bag = Bag::from_owned(ctx.catalog, &ctx.player.owned);
    for &id in extra {
        let used = ctx.catalog.recipe(id, &bag.ids()).consumed();
        bag.take(ctx.catalog, ctx.player.ranged, id, &used, now);
    }
    let mut profile = Profile::default();
    let minute = ctx.clock.anchors.get(anchor).copied().unwrap_or(now);
    let weights = scene_weights(ctx.player.lane, now, situation, minute);
    let point = Point {
        minute,
        weight: 1.0,
        scenes: trimmed(weights, 0.1),
        anchor,
        blend: 0.0,
    };
    let held = bag.held(ctx.catalog, ctx.player.lane, ctx.player.ranged, minute);
    profile.add(stock(ctx.catalog, eval, held), &point, 1.0);
    profile
}

/// Takes from each ranking in turn until `count` different ones are picked.
fn take_turns(rankings: &[Vec<(f64, u32)>], count: usize) -> Vec<u32> {
    let mut sorted: Vec<Vec<(f64, u32)>> = rankings.to_vec();
    for ranking in &mut sorted {
        ranking.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    }
    let longest = sorted.iter().map(Vec::len).max().unwrap_or(0);
    let mut picked = Vec::new();
    for place in 0..longest {
        for ranking in &sorted {
            if let Some(&(_, id)) = ranking.get(place) {
                if picked.len() < count && !picked.contains(&id) {
                    picked.push(id);
                }
            }
        }
    }
    picked
}

pub(crate) fn prune(ctx: &Context, eval: &mut Evaluator, shape: &Shape, s: &Situation) -> Pool {
    let all: Vec<u32> = shape.items.iter().chain(&shape.boots).copied().collect();
    let mut profiles: Vec<Profile> = all
        .iter()
        .map(|&id| instant(ctx, eval, s, &[id], ALONE))
        .collect();
    profiles.push(instant(ctx, eval, s, &[], ALONE));
    let mut solo = values(eval, &profiles);
    let base = solo.pop().unwrap_or(0.0);
    let worth: BTreeMap<u32, f64> = all
        .iter()
        .zip(&solo)
        .map(|(&id, v)| (id, v - base))
        .collect();
    let owned = Bag::from_owned(ctx.catalog, &ctx.player.owned).ids();
    // The cut tells candidates apart, so each is held to what it has to prove at the place it may
    // take: one rare as the first item and usual as the third is not cut for the first.
    let doubt = |held: &[u32], id: u32| {
        let held = [owned.as_slice(), held].concat();
        ctx.handicap.least(ctx.catalog, &held, id)
    };
    let gain = |id: &u32| worth.get(id).copied().unwrap_or(0.0) - doubt(&[], *id);
    let price = |id: u32| ctx.catalog.recipe(id, &owned).missing(ctx.catalog).max(1.0);
    let per_gold = |id: u32| gain(&id) / price(id);

    let mut best: Vec<(f64, u32)> = shape.items.iter().map(|&id| (gain(&id), id)).collect();
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let joins = |with: &[u32], id| shape.fits(ctx.catalog, with, id) && shape.agrees(with, id);
    let mut core: Vec<u32> = Vec::new();
    for &(_, id) in &best {
        if core.len() < CORE.min(shape.item_slots) && joins(&core, id) {
            core.push(id);
        }
    }

    // Each candidate takes the place of whatever in the core it cannot sit with.
    let mut pairs = Vec::new();
    let mut besides = Vec::new();
    for &id in &shape.items {
        let mut beside: Vec<u32> = Vec::new();
        for &other in core.iter().filter(|&&o| o != id) {
            beside.push(other);
            if !joins(&beside, id) {
                beside.pop();
            }
        }
        besides.push(beside.clone());
        pairs.push(instant(ctx, eval, s, &beside, JOINED));
        beside.push(id);
        pairs.push(instant(ctx, eval, s, &beside, JOINED));
    }
    let combined = values(eval, &pairs);
    let with_core: Vec<(f64, u32)> = shape
        .items
        .iter()
        .zip(combined.chunks(2).zip(&besides))
        .filter_map(|(&id, (pair, beside))| match pair {
            [without, with] => Some((with - without - doubt(beside, id), id)),
            _ => None,
        })
        .collect();
    let by_gold: Vec<(f64, u32)> = shape.items.iter().map(|&id| (per_gold(id), id)).collect();
    let order: Vec<u32> = best.iter().map(|&(_, id)| id).collect();
    let items = take_turns(&[best, with_core, by_gold], ctx.config.candidates);

    let boots_solo: Vec<(f64, u32)> = shape.boots.iter().map(|&id| (gain(&id), id)).collect();
    let boots = take_turns(&[boots_solo], ctx.config.boots_candidates);

    // What gold not yet planned brings is what the fights say: no discount in it.
    let brings = |id: u32| worth.get(&id).copied().unwrap_or(0.0) / price(id);
    let mut rates: Vec<f64> = items.iter().map(|&id| brings(id).max(0.0)).collect();
    rates.sort_by(f64::total_cmp);
    let rate = TAIL_SHARE * rates.get(rates.len() / 2).copied().unwrap_or(0.0);
    Pool {
        items: shape.with_openers(&order, items),
        boots,
        worth,
        rate,
    }
}
