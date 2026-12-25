//! Pieces the simulator has a word of its own for, instead of a triggered effect.

use combat::{Condition, Counted, Effect, Rule, Strike};
use gamedata::gear::{Condition as When, Effect as Does, GearStat, On, Piece, Trigger};
use gamedata::kit::{Hit, HitKind, StateKind, Timing, When as Counts};

use super::wait::hasted;
use super::{event, hits, keep, stacking};
use crate::context::{ordinary, Ctx};
use crate::formula::{lower, number, scaled};
use crate::guess;
use crate::kit;
use crate::left_out::{LeftOut, Why};
use crate::shield;
use crate::words;

/// `None` when the effect has to go into the triggered one; empty when there is nothing to add.
pub(super) fn effect(ctx: &Ctx, piece: &Piece, does: &Does, wait: f64) -> Option<Vec<Effect>> {
    let one = |effect| Some(vec![effect]);
    let hidden = piece.conditions.iter().any(|when| matches!(when, When::Unseen(_)));
    let free = piece.cooldown.is_none() && !hidden && keep::live(&piece.conditions).is_empty();
    match (piece.trigger, does) {
        (_, does) if stacking::stacking(does).is_some() => Some(Vec::new()),
        (_, Does::Chain { .. }) => Some(Vec::new()),
        (_, Does::Execute { below }) => one(Effect::Execute { below: number(ctx, below, 1), ability: None }),
        (_, Does::Revive { health, delay, .. }) => {
            let share = number(ctx, health, 1) / ctx.stats().health.max(1.0);
            one(Effect::Revive { health_share: share.clamp(0.01, 1.0), delay: *delay, cooldown: wait })
        }
        (_, Does::Defer { share, seconds }) => {
            one(Effect::Rule(Rule::Defer { share: number(ctx, share, 1), seconds: *seconds }))
        }
        (Trigger::AttackTaken, Does::Hit(hit)) => {
            let wounds = piece.effects.iter().find_map(|does| match does {
                Does::Grievous { seconds, .. } => Some(*seconds),
                _ => None,
            });
            let damage = scaled(lower(ctx, &hit.formula, 1), hit.count);
            let kind = words::damage(hit.kind)?;
            one(Effect::Reflect { kind, damage, anti_heal_seconds: wounds.unwrap_or(0.0) })
        }
        (Trigger::AttackTaken, Does::Grievous { .. }) => Some(Vec::new()),
        (Trigger::MagicDamage, Does::Grievous { .. }) if ctx.who.casts.magic == 0 => Some(Vec::new()),
        (_, Does::Grievous { seconds, .. }) => one(Effect::AntiHeal { seconds: *seconds }),
        (Trigger::OutOfCombat { .. }, Does::Shield { hit, .. }) => {
            one(Effect::Barrier { amount: lower(ctx, &hit.formula, 1), magic_only: hit.magic_only })
        }
        (Trigger::OutOfCombat { .. }, _) => Some(Vec::new()),
        (Trigger::LowHealth { below }, Does::Shield { hit, seconds, decays, .. }) if hit.when == Counts::Always => {
            one(Effect::Lifeline {
                cooldown: wait,
                below,
                shield: lower(ctx, &hit.formula, 1),
                heal: combat::Formula::default(),
                seconds: shield::seconds(seconds.unwrap_or(guess::SHIELD_SECONDS), *decays),
                magic_only: hit.magic_only,
            })
        }
        (Trigger::NthAttack { every }, Does::OnHitAgain { share }) => {
            let held = if piece.conditions.contains(&When::FullStacks) { guess::STAYS_FULL } else { 1.0 };
            let share = held * share / f64::from(every.max(1));
            hits::uncounted(ctx, &piece.name, share);
            one(Effect::Rule(Rule::OnHitAgain { share }))
        }
        (Trigger::NthAttack { every }, Does::LifeStealApplies { share }) if free => {
            Some(hits::drains_every(ctx, piece, every, *share))
        }
        (Trigger::AttackAfterCast { .. }, Does::OnHitAgain { share }) => {
            // Only the attacks that let it go: as many as the wait and the casts allow.
            let per_second = (1.0 / wait.max(0.25)).min(ctx.who.casts.hits_per_second);
            let share = share * (per_second / ctx.stats().attack_speed.max(0.2)).min(1.0);
            hits::uncounted(ctx, &piece.name, share);
            one(Effect::Rule(Rule::OnHitAgain { share }))
        }
        (Trigger::NthAttack { every }, Does::Amplify(more)) if more.seconds.is_none() => {
            let takes = f64::from(every) / ctx.stats().attack_speed.max(0.2);
            one(super::amplify::lasting(ctx, more, &[Condition::AfterSeconds(takes)]))
        }
        (_, Does::Hit(hit) | Does::Adaptive(hit)) => dealt(ctx, piece, does, hit, free, wait),
        (Trigger::AttackAfterCast { .. }, Does::Control(control)) => {
            let mut crowd = kit::held(ctx, &piece.name, std::slice::from_ref(control), 1).crowd();
            // Frost on the ground: it slows whoever is on it, and they walk out.
            if let (On::Area, Some(radius)) = (piece.on, piece.radius) {
                for slow in &mut crowd.slows {
                    let out = radius / (ordinary().base_move_speed * (1.0 - slow.share).max(0.1));
                    slow.seconds = slow.seconds.min(out);
                }
            }
            one(Effect::AfterCast { hits: Vec::new(), cooldown: wait, crowd })
        }
        _ => None,
    }
}

/// Damage that travels with attacks, counts them or burns.
fn dealt(ctx: &Ctx, piece: &Piece, does: &Does, hit: &Hit, free: bool, wait: f64) -> Option<Vec<Effect>> {
    if hit.when != Counts::Always || !matches!(piece.on, On::Target | On::Area) {
        return None;
    }
    let physical = matches!(does, Does::Adaptive(_)) && ctx.known().physical;
    let kind = match does {
        Does::Adaptive(_) if physical => HitKind::Physical,
        Does::Adaptive(_) => HitKind::Magic,
        _ => hit.kind,
    };
    let kind = words::damage(kind)?;
    let strike = |share: f64| Strike {
        kind,
        damage: scaled(lower(ctx, &hit.formula, 1), hit.count * share),
        crit: kit::crits(hit),
    };
    let lasting = matches!(hit.timing, Timing::Every { .. } | Timing::Over(_));
    match piece.trigger {
        Trigger::Attack if free && !lasting => Some(vec![Effect::OnHit { kind, damage: strike(1.0).damage }]),
        Trigger::AttackAfterCast { .. } => {
            Some(vec![Effect::AfterCast { hits: vec![strike(1.0)], cooldown: wait, crowd: Default::default() }])
        }
        Trigger::NthAttack { every } if free => Some(vec![Effect::EveryNth {
            counted: Counted::ATTACKS,
            every,
            per_target: false,
            hits: vec![strike(1.0)],
            per_stack: Vec::new(),
            crowd: Default::default(),
        }]),
        Trigger::AbilityHit | Trigger::UltimateHit if lasting => {
            let casts = &ctx.who.casts;
            let ultimate = piece.trigger == Trigger::UltimateHit;
            let mask = if ultimate { casts.of(gamedata::kit::Slot::R) } else { u16::MAX };
            let applied = Counted { attacks: false, abilities: casts.damaging & mask };
            let (every, seconds) = match &hit.timing {
                Timing::Every { interval, seconds } => {
                    (*interval, seconds.as_ref().map_or(guess::MARK_SECONDS, |s| number(ctx, s, 1)))
                }
                Timing::Over(seconds) => (number(ctx, seconds, 1), number(ctx, seconds, 1)),
                _ => return None,
            };
            // A burn cannot wait for a moment of the fight: it counts for the rest of it.
            let late = keep::live(&piece.conditions).iter().any(|when| matches!(when, Condition::AfterSeconds(_)));
            let share = if late { guess::AFTER_WARMUP } else { 1.0 };
            Some(vec![Effect::Burn { applied, seconds, hits: vec![strike(share / every.max(0.1))] }])
        }
        _ => None,
    }
}

/// Things pressed that a player keeps for a moment, which the simulator watches for by itself.
pub(super) fn pressed(ctx: &Ctx, pieces: &[&Piece]) -> Option<crate::late::Late<'static, Vec<Effect>>> {
    let stasis = |piece: &&Piece| {
        let given = piece.effects.iter().find_map(|does| match does {
            Does::State(state) if state.kind == StateKind::Stasis => state.seconds.as_ref(),
            _ => None,
        })?;
        let cooldown = hasted(ctx, piece, pieces);
        // What has no cooldown breaks when it is used.
        let cooldown = if cooldown > 0.0 { cooldown } else { guess::USED_UP };
        Some(Effect::Stasis { below: guess::WAY_OUT_BELOW, seconds: number(ctx, given, 1), cooldown })
    };
    pieces.iter().find_map(stasis).map(|effect| crate::late::Late::Ready(vec![effect]))
}

pub(super) fn is_pressed(does: &Does) -> bool {
    matches!(does, Does::State(state) if state.kind == StateKind::Stasis)
}

/// Stats that stand for something the simulator has no word for.
pub(super) fn flat(ctx: &Ctx, piece: &Piece) -> Vec<(GearStat, f64)> {
    let mut out = Vec::new();
    for does in &piece.effects {
        if let Does::Chain { alone_heal, alone_shield, .. } = does {
            // Every heal and shield given lands that much more, on another ally or on the same.
            if !ctx.who.alone && *alone_heal > 0.0 && event::helps(piece) {
                out.push((GearStat::HealShieldPower, *alone_heal));
                let apart = (alone_shield - alone_heal).abs();
                if apart > 0.0 {
                    let what = "shields chain by the share of heals";
                    ctx.note(|| LeftOut::new(&piece.name, what, Why::Guessed, apart));
                }
            }
        }
    }
    out
}
