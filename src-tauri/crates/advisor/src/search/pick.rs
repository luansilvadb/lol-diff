//! The path chosen among those valued, of those as good as each other the one that starts cheapest
//! and the most used one, and boots are only left out, or put off to where they are not reached, when
//! that is clearly better.

use super::beam::first_item;
use super::context::Context;
use super::shape::Shape;
use super::used::{cheapest, most_used};
use crate::catalog::Catalog;
use crate::hold::is_same_next;
use crate::value::scale::worth_of;

/// Paths this close to the best are as good as it: a share of the gain, and never less than what
/// a quarter of a potion is worth, the cheapest thing there is to buy.
pub(super) const TIE_SHARE: f64 = 0.01;
const TIE_SECONDS: f64 = worth_of(12.0);
/// How much better a path without boots in time has to be: the price of the basic pair, or this
/// share of the gain.
const BOOTS_SKIP_SECONDS: f64 = worth_of(300.0);
const BOOTS_SKIP_SHARE: f64 = 0.12;
/// A second path is only worth telling if it starts differently within this many targets.
const START: usize = 3;

/// Orders compare by their targets, cheapest first: it depends on nothing but the items.
pub(crate) fn order_key(catalog: &Catalog, order: &[u32]) -> Vec<(u32, u32)> {
    order
        .iter()
        .map(|&id| (catalog.price(id) as u32, id))
        .collect()
}

pub(crate) type Valued = (Vec<u32>, f64);

/// A path, and the best one of all that starts differently from it.
pub(crate) type Told = (Valued, Option<Valued>);

/// How far behind `path` another still is as good as it: a share of what `path` gains.
fn tie(ctx: &Context, path: &Valued, idle: f64) -> f64 {
    (ctx.gain(&path.0, path.1, idle) * TIE_SHARE).max(TIE_SECONDS)
}

/// The paths as good as the chosen one, best first, with boots in time like any other that is told.
pub(crate) fn tied<'v>(
    ctx: &Context,
    shape: &Shape,
    valued: &'v [Valued],
    chosen: &Valued,
    idle: f64,
) -> Vec<&'v Valued> {
    let catalog = ctx.catalog;
    let least = chosen.1 - tie(ctx, chosen, idle);
    let told =
        |v: &&Valued| v.1 >= least && shape.shod(catalog, &v.0) && shape.placed(catalog, &v.0);
    let mut close: Vec<&Valued> = valued.iter().filter(told).collect();
    close.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    close
}

/// Of those of `list` as good as the best: the one that starts cheapest, and the most used one. The
/// last recommendation is both, and where only its next item is left among them, both go for that.
fn choose<'a>(
    ctx: &Context,
    list: &[&'a Valued],
    idle: f64,
    preferred: Option<&[u32]>,
) -> Option<(&'a Valued, &'a Valued)> {
    let top = list.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let least = top.1 - tie(ctx, top, idle);
    let close = list.iter().copied().filter(|v| v.1 >= least);
    let mut close: Vec<&Valued> = close.collect();
    let kept = close.iter().find(|v| preferred == Some(v.0.as_slice()));
    if let Some(&kept) = kept {
        return Some((kept, kept));
    }
    // A tie is no reason to go for another next item than the recommended one.
    let same = |v: &&Valued| preferred.is_some_and(|told| is_same_next(ctx.catalog, &v.0, told));
    if close.iter().any(same) {
        close.retain(same);
    }
    let cheapest = cheapest(ctx, &close)?;
    Some((cheapest, most_used(ctx, &close).unwrap_or(cheapest)))
}

/// The path with its boots, unless the one without them is clearly better.
fn shod_or_bare<'a>(
    ctx: &Context,
    (shod, bare): (Option<&'a Valued>, Option<&'a Valued>),
    idle: f64,
) -> Option<&'a Valued> {
    match (shod, bare) {
        (Some(shod), Some(bare)) => {
            let gain = ctx.gain(&shod.0, shod.1, idle);
            let needed = BOOTS_SKIP_SECONDS.max(gain * BOOTS_SKIP_SHARE);
            Some(if bare.1 > shod.1 + needed { bare } else { shod })
        }
        (shod, bare) => shod.or(bare),
    }
}

/// The chosen path with its value, among those whose first item is `first`, and the most used one
/// that ties with it, where that is another.
pub(crate) fn pick<'v>(
    ctx: &Context,
    shape: &Shape,
    (valued, first): (&'v [Valued], Option<u32>),
    idle: f64,
    preferred: Option<&[u32]>,
) -> (Option<Told>, Option<Told>) {
    let catalog = ctx.catalog;
    let (with, without): (Vec<&Valued>, Vec<&Valued>) =
        valued.iter().partition(|v| shape.shod(catalog, &v.0));
    let begun = |list: &[&'v Valued]| -> Vec<&'v Valued> {
        let all = list.iter().copied();
        all.filter(|v| first_item(catalog, &v.0) == first).collect()
    };
    let shod = choose(ctx, &begun(&with), idle, preferred);
    let bare = choose(ctx, &begun(&without), idle, preferred);
    let cheapest = (shod.map(|one| one.0), bare.map(|one| one.0));
    let used = (shod.map(|one| one.1), bare.map(|one| one.1));
    let cheapest = shod_or_bare(ctx, cheapest, idle);
    let used = shod_or_bare(ctx, used, idle);
    let start = |order: &[u32]| order.iter().take(START).copied().collect::<Vec<u32>>();
    let told = |chosen: &Valued| {
        let second = with
            .iter()
            .copied()
            .filter(|v| start(&v.0) != start(&chosen.0) && shape.placed(catalog, &v.0))
            .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.cmp(&a.0)));
        (chosen.clone(), second.cloned())
    };
    let rival = used.filter(|used| cheapest.is_some_and(|other| other.0 != used.0));
    (cheapest.map(told), rival.map(told))
}
