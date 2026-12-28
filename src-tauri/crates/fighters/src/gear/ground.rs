//! What a piece puts on the ground: whoever stands there walks out of it.

use combat::mitigation::{effective, multiplier};
use gamedata::gear::{Effect as Does, On, Piece, Trigger};
use gamedata::kit::{Hit, HitKind, Kit, Slot, Timing, When};

use crate::context::{ordinary, Ctx, Who};
use crate::formula::number;
use crate::{guess, kit};

/// The radius of a circle that is put somewhere in range and takes its time to come down. What goes
/// off around its owner, or on whom it hit, has no range of its own and goes along with them.
pub(super) fn circle(ctx: &Ctx, piece: &Piece) -> Option<f64> {
    let late = piece.effects.iter().any(|does| matches!(does, Does::Delayed { .. }));
    radius(ctx, piece).filter(|_| late && piece.on == On::Area && piece.range.is_some())
}

/// The radius of the piece, which grows with the damage that put it down where it has a largest one.
pub(super) fn radius(ctx: &Ctx, piece: &Piece) -> Option<f64> {
    let least = piece.radius?;
    let by = ctx.who.ultimate_hit.as_ref().filter(|_| piece.trigger == Trigger::UltimateHit);
    let (Some(most), Some(hit)) = (piece.max_radius, by) else { return Some(least) };
    // "Radius increases based on damage done 250 (+2^(Damage Amount/100)), with a maximum radius of
    // 550": <https://www.leagueoflegends.com/en-us/news/game-updates/patch-14-1-notes/>. Damage
    // "done" is what gets past the resistances, less what the fighter pierces of them.
    Some((least + 2.0_f64.powf(instance(ctx, hit) / 100.0)).min(most.max(least)))
}

/// The hit of the ultimate that puts a zone down: what lands at once comes before what lasts.
pub(crate) fn ultimate_hit(who: &Who, kit: &Kit) -> Option<Hit> {
    let key = kit::keys(&Ctx::early(who), kit).into_iter().find(|key| key.slot == Slot::R)?;
    let hurts = |hit: &&Hit| {
        matches!(hit.kind, HitKind::Physical | HitKind::Magic | HitKind::True)
            && !matches!(hit.timing, Timing::NextAttack | Timing::PerAttack)
    };
    let first = |when: When| {
        let of = || key.sheet.hits.iter().filter(hurts).filter(move |hit| hit.when == when);
        of().find(|hit| matches!(hit.timing, Timing::Instant)).or_else(|| of().next())
    };
    let chosen = first(When::Always).or_else(|| first(When::AtBest))?;
    Some(one_blow(&key.sheet.hits, chosen).clone())
}

/// A zone is made by one blow: where the sheet has a total and, beside it, what one of the blows in
/// it deals, the blow.
fn one_blow<'a>(hits: &'a [Hit], chosen: &'a Hit) -> &'a Hit {
    if !chosen.source.contains("Total") {
        return chosen;
    }
    let single = chosen.source.replacen("Total", "", 1);
    hits.iter().find(|hit| hit.source == single && hit.kind == chosen.kind).unwrap_or(chosen)
}

/// What one instance of `hit` deals to an ordinary enemy: each makes its own zone, not their sum.
fn instance(ctx: &Ctx, hit: &Hit) -> f64 {
    let rank = ctx.who.rank(hit.ranks_of.unwrap_or(Slot::R)).max(1);
    let ticks = match &hit.timing {
        // One amount for the whole while, which the game deals in ticks. A total is that even where the
        // key lands it more than once: the count then says how often the whole of it happens.
        Timing::Over(seconds) if hit.count <= 1.0 || hit.source.contains("Total") => {
            (number(ctx, seconds, rank) / guess::DAMAGE_TICK).max(1.0)
        }
        _ => 1.0,
    };
    number(ctx, &hit.formula, rank) * through(ctx, hit.kind) / ticks
}

/// The share of damage of a kind that gets past what an ordinary enemy has left against the fighter.
fn through(ctx: &Ctx, kind: HitKind) -> f64 {
    let (own, enemy) = (ctx.stats(), ordinary());
    let left = |resist, percent, flat| multiplier(effective(resist, 0.0, 0.0, percent, flat));
    match kind {
        HitKind::Physical => left(enemy.armor, own.armor_pen, own.lethality),
        HitKind::Magic => left(enemy.magic_resist, own.magic_pen, own.magic_pen_flat),
        _ => 1.0,
    }
}

/// Seconds an ordinary champion, slowed by `slow`, stays on the ground that a piece covers.
pub(super) fn stay(ctx: &Ctx, piece: &Piece, slow: f64) -> Option<f64> {
    let radius = radius(ctx, piece).filter(|_| piece.on == On::Area)?;
    Some(radius / (ordinary().base_move_speed * (1.0 - slow).max(0.1)))
}
