//! Which of the paths that are as good as each other to tell: the one most players go by.

use super::context::Context;
use super::late::stays;
use super::pick::{order_key, Valued};
use crate::catalog::Kind;
use crate::margin::ITEM_MARGIN;

/// Paths whose discounts are no further apart are used about alike: what an item made four times
/// for each five of the most made one has to prove, ln(5 / 4) of the margin.
const ALIKE_SECONDS: f64 = ITEM_MARGIN * 0.2231;

/// How many finished items of `order` the minutes valued get to.
fn reached(ctx: &Context, order: &[u32]) -> usize {
    let got = order.get(..stays(ctx, order)).unwrap_or(order);
    let finished = |&&id: &&u32| ctx.catalog.kind(id) == Some(Kind::Finished);
    got.iter().filter(finished).count()
}

/// How many finished items of `order` come before its finished boots.
fn before_boots(ctx: &Context, order: &[u32]) -> usize {
    let pair = |&id: &u32| ctx.catalog.kind(id) == Some(Kind::Boots);
    let at = order.iter().position(pair).unwrap_or(0);
    let finished = |&&id: &&u32| ctx.catalog.kind(id) == Some(Kind::Finished);
    order.iter().take(at).filter(finished).count()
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

/// The most used of `close`, counted as the margin counts it. Of those used about alike, as all are
/// where nothing was counted, the one that starts cheapest. None finishes its boots later than the
/// cheapest of all does: a tie is no reason to put them off.
pub(super) fn most_used<'a>(ctx: &Context, close: &[&'a Valued]) -> Option<&'a Valued> {
    let cheapest = cheapest_of(ctx);
    let latest = before_boots(ctx, &close.iter().copied().min_by_key(&cheapest)?.0);
    let soon = close.iter().copied();
    let soon: Vec<&Valued> = soon.filter(|v| before_boots(ctx, &v.0) <= latest).collect();
    // What a path does not get to is chosen again (`late`): all are compared as far as the one
    // that gets least far, or the shorter would have less held against it.
    let places = soon.iter().map(|v| reached(ctx, &v.0)).min()?;
    let rare = soon.iter().map(|&v| (v, rarity(ctx, &v.0, places)));
    let rare: Vec<(&Valued, f64)> = rare.collect();
    let least = rare.iter().fold(f64::INFINITY, |a, one| a.min(one.1));
    let alike = rare.iter().filter(|one| one.1 <= least + ALIKE_SECONDS);
    alike.map(|one| one.0).min_by_key(cheapest)
}

fn cheapest_of<'c>(ctx: &'c Context) -> impl Fn(&&Valued) -> Vec<(u32, u32)> + 'c {
    move |v| order_key(ctx.catalog, &v.0)
}
