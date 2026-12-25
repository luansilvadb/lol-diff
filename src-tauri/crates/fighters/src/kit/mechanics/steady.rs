//! Mechanics that change how the champion's own attacks and damage work all fight long.

use combat::{Effect, Filter, Rule, Strike};
use gamedata::kit::{Hit, HitKind, Mechanic};

use super::PASSIVE;
use crate::context::{ordinary, Ctx};
use crate::formula::{number, scaled};
use crate::guess;
use crate::kit::{control, hits};
use crate::left_out::{LeftOut, Why};

pub(super) fn effects(ctx: &Ctx, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let casts = &ctx.who.casts;
    match mechanic {
        Mechanic::Magazine { shots, reload_seconds, last } => vec![Effect::Magazine {
            shots: *shots,
            reload_seconds: reload_seconds.unwrap_or(guess::RELOAD_SECONDS),
            last: hits::strikes(ctx, last, rank, 1.0),
        }],
        Mechanic::AttackIs { hits: dealt } => vec![Effect::AttackIs { hits: hits::strikes(ctx, dealt, rank, 1.0) }],
        Mechanic::WhileReady { slot, hits: dealt } => {
            let ready = casts.index(*slot);
            let effect = |ability| Effect::WhileReady { ability, hits: hits::strikes(ctx, dealt, rank, 1.0) };
            ready.map(effect).into_iter().collect()
        }
        Mechanic::Execute { slot, below } => {
            vec![Effect::Execute { below: *below, ability: casts.index(*slot) }]
        }
        Mechanic::ExecuteUnder { slot, health } => {
            // A flat line is a share of an ordinary target's health.
            let below = (number(ctx, health, rank) / ordinary().health).clamp(0.0, 0.5);
            vec![Effect::Execute { below, ability: casts.index(*slot) }]
        }
        Mechanic::KeyHaste { slot, amount, .. } => {
            let haste = number(ctx, amount, rank);
            vec![Effect::Rule(Rule::Haste { abilities: casts.of(*slot), haste })]
        }
        Mechanic::Revive { health, seconds, .. } => {
            let share = number(ctx, health, rank) / ctx.stats().health.max(1.0);
            vec![Effect::Revive { health_share: share.clamp(0.01, 1.0), delay: seconds.unwrap_or(guess::MARK_SECONDS) }]
        }
        Mechanic::DealtAgain { of, share, .. } => {
            let of = if *of == HitKind::Physical { Filter::Physical } else { Filter::Magic };
            vec![Effect::Rule(Rule::Empower { share: number(ctx, share, rank), of })]
        }
        Mechanic::BuildsUp { seconds, least, most } => builds_up(ctx, *seconds, least, most, rank),
        Mechanic::InForm { form: None, hits: dealt, controls, .. } => {
            let mut out = on_hit(ctx, hits::strikes(ctx, dealt, rank, 1.0));
            let held = control::held(ctx, PASSIVE, controls, rank);
            out.extend(held.slows.iter().map(|s| Effect::SlowOnHit { share: s.share, seconds: s.seconds }));
            out
        }
        // These two are stats of the champion: see `permanent`.
        Mechanic::Drain { .. } => Vec::new(),
        other => {
            let debug = format!("{other:?}");
            let name = debug.split([' ', '{', '(']).next().unwrap_or_default().to_string();
            ctx.note(|| LeftOut::new(PASSIVE, name, Why::NoWord, 0.0));
            Vec::new()
        }
    }
}

pub(crate) fn on_hit(ctx: &Ctx, strikes: Vec<Strike>) -> Vec<Effect> {
    let effect = |strike: Strike| Effect::OnHit { kind: strike.kind, damage: with_crits(ctx, strike) };
    strikes.into_iter().map(effect).collect()
}

/// Attacks that hurt more the longer the wait since the last one: at the fighter's own pace.
fn builds_up(ctx: &Ctx, seconds: f64, least: &[Hit], most: &[Hit], rank: u8) -> Vec<Effect> {
    let wait = 1.0 / ctx.stats().attack_speed.max(0.2);
    let grown = (wait / seconds.max(0.1)).min(1.0);
    let mut out = Vec::new();
    for (hit, share) in least.iter().map(|h| (h, 1.0 - grown)).chain(most.iter().map(|h| (h, grown))) {
        out.extend(on_hit(ctx, hits::strikes(ctx, std::slice::from_ref(hit), rank, share)));
    }
    out
}

/// The average critical part of an attack, for hits that have to carry it by themselves.
fn with_crits(ctx: &Ctx, strike: Strike) -> combat::Formula {
    if !strike.crit {
        return strike.damage;
    }
    let stats = ctx.stats();
    scaled(strike.damage, 1.0 + stats.crit_chance * (stats.crit_damage - 1.0))
}
