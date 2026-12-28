//! The one path chosen among those valued: of those as good as each other the most used one, and
//! boots are only left out, or put off to where they are not reached, when that is clearly better.

use super::beam::first_item;
use super::context::Context;
use super::shape::Shape;
use super::used::most_used;
use crate::catalog::Catalog;
use crate::value::scale::worth_of;

/// Paths this close to the best are as good as it: a share of the gain, and never less than what
/// a quarter of a potion is worth, the cheapest thing there is to buy.
const TIE_SHARE: f64 = 0.01;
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

fn choose<'a>(
    ctx: &Context,
    list: &[&'a Valued],
    idle: f64,
    preferred: Option<&[u32]>,
) -> Option<&'a Valued> {
    let top = list.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1))?;
    let least = top.1 - tie(ctx, top, idle);
    let close = list.iter().copied().filter(|v| v.1 >= least);
    let close: Vec<&Valued> = close.collect();
    let kept = close.iter().find(|v| preferred == Some(v.0.as_slice()));
    kept.copied().or_else(|| most_used(ctx, &close))
}

/// The chosen path with its value, among those whose first item is `first`, and the best one of
/// all that starts differently.
pub(crate) fn pick<'v>(
    ctx: &Context,
    shape: &Shape,
    (valued, first): (&'v [Valued], Option<u32>),
    idle: f64,
    preferred: Option<&[u32]>,
) -> (Option<Valued>, Option<Valued>) {
    let catalog = ctx.catalog;
    let (with, without): (Vec<&Valued>, Vec<&Valued>) =
        valued.iter().partition(|v| shape.shod(catalog, &v.0));
    let begun = |list: &[&'v Valued]| -> Vec<&'v Valued> {
        let all = list.iter().copied();
        all.filter(|v| first_item(catalog, &v.0) == first).collect()
    };
    let shod = choose(ctx, &begun(&with), idle, preferred);
    let bare = choose(ctx, &begun(&without), idle, preferred);
    let chosen = match (shod, bare) {
        (Some(shod), Some(bare)) => {
            let gain = ctx.gain(&shod.0, shod.1, idle);
            let needed = BOOTS_SKIP_SECONDS.max(gain * BOOTS_SKIP_SHARE);
            Some(if bare.1 > shod.1 + needed { bare } else { shod })
        }
        (shod, bare) => shod.or(bare),
    };
    let start = |order: &[u32]| order.iter().take(START).copied().collect::<Vec<u32>>();
    let second = chosen.and_then(|chosen| {
        with.iter()
            .copied()
            .filter(|v| start(&v.0) != start(&chosen.0) && shape.placed(catalog, &v.0))
            .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
    });
    (chosen.cloned(), second.cloned())
}
