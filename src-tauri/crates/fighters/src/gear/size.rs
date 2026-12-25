//! About how much one effect of a piece is, for the notes of what a fighter does not carry.

use gamedata::gear::{Effect as Does, Piece};

use crate::context::Ctx;
use crate::formula::number;

/// The most of what the piece does. Leaves no trace of having read the final stats: a note alone
/// is no reason to translate a piece again.
pub(super) fn of_piece(ctx: &Ctx, piece: &Piece) -> f64 {
    quietly(ctx, || piece.effects.iter().map(|does| of(ctx, does)).fold(0.0, f64::max))
}

pub(super) fn quietly<T>(ctx: &Ctx, read: impl FnOnce() -> T) -> T {
    let asked_before = ctx.take_asked();
    let out = read();
    ctx.take_asked();
    if asked_before {
        ctx.ask();
    }
    out
}

pub(super) fn of(ctx: &Ctx, does: &Does) -> f64 {
    let largest = |effects: &[Does]| effects.iter().map(|effect| of(ctx, effect)).fold(0.0, f64::max);
    let much = match does {
        Does::Hit(hit) | Does::Adaptive(hit) | Does::Shield { hit, .. } => number(ctx, &hit.formula, 1) * hit.count,
        Does::Boost(raised) => number(ctx, &raised.amount, 1),
        Does::Grant(given) => number(ctx, &given.amount, 1),
        Does::Expose(more) | Does::Amplify(more) => number(ctx, &more.amount, 1),
        Does::Weaken { amount, .. } => number(ctx, amount, 1),
        Does::Redirect { share } => number(ctx, share, 1),
        Does::Shred(shred) => shred.armor.iter().chain(&shred.magic_resist).map(|f| number(ctx, f, 1)).sum(),
        Does::Stacking(stacking) => f64::from(stacking.max) * largest(&stacking.per_stack),
        Does::Delayed { effects, .. } | Does::Lasting { effects, .. } | Does::ForEachHit { effects, .. } => {
            largest(effects)
        }
        _ => 0.0,
    };
    much.abs()
}
