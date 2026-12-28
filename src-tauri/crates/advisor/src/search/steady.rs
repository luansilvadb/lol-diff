//! Which first item to go for when several are as good as each other: the one that stays good when
//! the match is not quite what it looks like, and not the one that won by a hair in the single
//! match that was looked at.

use super::beam::first_item;
use super::context::Context;
use super::pick::{order_key, Valued};
use super::shape::Shape;
use crate::economy::income::gold_at;
use crate::value::memo::Evaluator;

/// Two starts are as good as each other within this share of the gain. Against a search many times
/// as large the usual one loses more than this in one match of ten (the README of `coach`): a
/// smaller difference may be the search's own doing.
pub(super) const TIE: f64 = 0.05;
/// Starts compared at most.
const STARTS: usize = 4;
/// The matches the tied ones are compared in, by the gold in them over the usual for the minute.
/// They are the same whatever I have right now: compared around my own gold, the yardstick would
/// move with it, and a few coins would turn a tie over that was no closer to being decided.
const GOLD: [f64; 3] = [0.8, 1.0, 1.2];
/// The usual gold stands for mine only as far as this many times more or less.
const FAR: f64 = 1.3;

/// The best path of each first item that ties with the best of all, best first.
fn tied<'a>(ctx: &Context, shape: &Shape, valued: &'a [Valued], idle: f64) -> Vec<&'a Valued> {
    let shod = |v: &&Valued| shape.shod(ctx.catalog, &v.0);
    let mut ranked: Vec<&Valued> = valued.iter().filter(shod).collect();
    if ranked.is_empty() {
        ranked = valued.iter().collect();
    }
    ranked.sort_by(|a, b| {
        let key = |v: &Valued| order_key(ctx.catalog, &v.0);
        b.1.total_cmp(&a.1).then_with(|| key(a).cmp(&key(b)))
    });
    let least = ranked
        .first()
        .map_or(0.0, |top| top.1 - TIE * ctx.gain(&top.0, top.1, idle));
    let mut begun: Vec<Option<u32>> = Vec::new();
    ranked.retain(|v| {
        let first = first_item(ctx.catalog, &v.0);
        let new = v.1 >= least && !begun.contains(&first);
        begun.push(first);
        new
    });
    ranked.truncate(STARTS);
    ranked
}

/// The usual gold for the minute over mine.
pub(super) fn usual(ctx: &Context) -> f64 {
    let usual = gold_at(ctx.player.lane, ctx.player.minute);
    if ctx.player.earned <= 0.0 {
        return 1.0;
    }
    (usual / ctx.player.earned).clamp(1.0 / FAR, FAR)
}

/// The first item to go for, where more than one could be. `ctx` is the match with the usual gold.
pub(super) fn steadiest(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    (valued, idle): (&[Valued], f64),
    preferred: Option<&[u32]>,
) -> Option<u32> {
    let tied = tied(ctx, shape, valued, idle);
    let first = |v: &Valued| first_item(ctx.catalog, &v.0);
    if tied.len() < 2 || ctx.rough {
        return tied.first().and_then(|v| first(v));
    }
    // What was already recommended has nothing to prove against its equals.
    let before = preferred.and_then(|order| first_item(ctx.catalog, order));
    if let Some(same) = tied.iter().find(|v| before.is_some() && first(v) == before) {
        return first(same);
    }
    let orders: Vec<Vec<u32>> = tied.iter().map(|v| v.0.clone()).collect();
    let mut sums = vec![0.0; orders.len()];
    let mut add = |values: Vec<f64>| {
        for (sum, value) in sums.iter_mut().zip(values) {
            *sum += value;
        }
    };
    for share in GOLD {
        add(ctx.with_gold(share).exact(eval, &orders));
    }
    if let Some(mut other) = eval.elsewhere() {
        add(ctx.exact(&mut other, &orders));
        eval.count(other.calls());
    }
    // The first of equals: the one that looked best.
    let all = tied.iter().zip(&sums);
    let best = all.reduce(|best, other| if other.1 > best.1 { other } else { best });
    best.and_then(|(v, _)| first(v))
}
