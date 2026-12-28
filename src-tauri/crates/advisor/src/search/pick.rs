//! The one path chosen among those valued: ties are settled the same way every time, and boots
//! are only left out, or put off to where they are not reached, when that is clearly better.

use super::beam::first_item;
use super::shape::Shape;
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

/// How far behind `value` a path still is as good as it.
fn tie(value: f64, idle: f64) -> f64 {
    ((value - idle) * TIE_SHARE).max(TIE_SECONDS)
}

/// The paths as good as the chosen one, best first, with boots in time like any other that is told.
pub(crate) fn tied<'v>(
    catalog: &Catalog,
    shape: &Shape,
    valued: &'v [Valued],
    chosen: &Valued,
    idle: f64,
) -> Vec<&'v Valued> {
    let least = chosen.1 - tie(chosen.1, idle);
    let told =
        |v: &&Valued| v.1 >= least && shape.shod(catalog, &v.0) && shape.placed(catalog, &v.0);
    let mut close: Vec<&Valued> = valued.iter().filter(told).collect();
    close.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    close
}

fn choose<'a>(
    catalog: &Catalog,
    list: &[&'a Valued],
    idle: f64,
    preferred: Option<&[u32]>,
) -> Option<&'a Valued> {
    let top = list.iter().map(|v| v.1).max_by(f64::total_cmp)?;
    let close = || {
        let least = top - tie(top, idle);
        list.iter().copied().filter(move |v| v.1 >= least)
    };
    close()
        .find(|v| preferred == Some(v.0.as_slice()))
        .or_else(|| close().min_by_key(|v| order_key(catalog, &v.0)))
}

/// The chosen path with its value, among those whose first item is `first`, and the best one of
/// all that starts differently.
pub(crate) fn pick<'v>(
    catalog: &Catalog,
    shape: &Shape,
    (valued, first): (&'v [Valued], Option<u32>),
    idle: f64,
    preferred: Option<&[u32]>,
) -> (Option<Valued>, Option<Valued>) {
    let (with, without): (Vec<&Valued>, Vec<&Valued>) =
        valued.iter().partition(|v| shape.shod(catalog, &v.0));
    let begun = |list: &[&'v Valued]| -> Vec<&'v Valued> {
        let all = list.iter().copied();
        all.filter(|v| first_item(catalog, &v.0) == first).collect()
    };
    let shod = choose(catalog, &begun(&with), idle, preferred);
    let bare = choose(catalog, &begun(&without), idle, preferred);
    let chosen = match (shod, bare) {
        (Some(shod), Some(bare)) => {
            let needed = BOOTS_SKIP_SECONDS.max((shod.1 - idle) * BOOTS_SKIP_SHARE);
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
