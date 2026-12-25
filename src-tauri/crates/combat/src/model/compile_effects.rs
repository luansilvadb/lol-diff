//! One arm per `Effect` that hurts: each writes only into its own mechanic. Counting mechanics,
//! extra attackers and protections are passed on.

use super::defense::Defense;
use super::lower::Against;
use super::offense::{Offense, Proc, Stack};
use super::payload::Hit;
use super::sanitize::{number, positive, share};
use super::{compile_counted, compile_defense, compile_extras};
use crate::input::Effect;

pub(crate) fn lower(
    effect: &Effect,
    source: u8,
    ctx: &Against,
    offense: &mut Offense,
    defense: &mut Defense,
) {
    let one = |kind: &crate::input::DamageType, damage| Hit {
        kind: *kind as usize,
        amount: ctx.amount(damage),
    };
    let every = |seconds: f64| 1.0 / number(seconds, 0.25, 1.0e4);
    match effect {
        Effect::OnHit { kind, damage } => offense.on_hit.push((source, one(kind, damage))),
        Effect::AttackIs { hits } => {
            let replaced = ctx.hits(hits).into_iter().map(|hit| (source, hit));
            offense.attack_is.extend(replaced);
        }
        Effect::AfterCast {
            hits,
            cooldown,
            crowd,
        } => offense.procs.push(Proc {
            source,
            counted: None,
            recharge: every(*cooldown),
            hits: ctx.hits(hits),
            crowd: ctx.snare(crowd),
        }),
        Effect::OnCooldown {
            counted,
            cooldown,
            hits,
        } => offense.procs.push(Proc {
            source,
            counted: Some(*counted),
            recharge: every(*cooldown),
            hits: ctx.hits(hits),
            crowd: Default::default(),
        }),
        Effect::Stacking {
            per_attack,
            per_cast,
            per_second,
            max,
            each,
        } => offense.stacks.push(Stack {
            per_attack: positive(*per_attack),
            per_cast: positive(*per_cast),
            per_second: positive(*per_second),
            max: positive(*max),
            each: *each,
        }),
        Effect::Reset { by, reset } => offense.resets.push((*by, *reset)),
        Effect::Amplify { share, when } => {
            let share = number(*share, -0.95, 10.0);
            offense.amps.push((source, share, *when));
        }
        // One ability's execute is worked into that ability (`compile`).
        Effect::Execute {
            below,
            ability: None,
        } => {
            offense.execute = offense.execute.max(number(*below, 0.0, 0.9));
            offense.execute_source = source;
        }
        Effect::Execute { .. } => {}
        Effect::Shred {
            armor,
            magic_resist,
            max_stacks,
        } => {
            let shred = &mut offense.shred;
            shred.0 = 1.0 - (1.0 - shred.0) * (1.0 - share(*armor));
            shred.1 = 1.0 - (1.0 - shred.1) * (1.0 - share(*magic_resist));
            shred.2 = shred.2.max(positive(*max_stacks));
            offense.shred_source = source;
        }
        Effect::AntiHeal { seconds } => {
            offense.anti_heal = offense.anti_heal.max(positive(*seconds));
        }
        Effect::SlowOnHit {
            share: slow,
            seconds,
        } => {
            let new = (share(*slow), positive(*seconds));
            if offense.slow_on_hit.is_none_or(|old| old < new) {
                offense.slow_on_hit = Some(new);
            }
        }
        Effect::Speed {
            share: extra,
            seconds,
        } => offense
            .speed
            .push((number(*extra, 0.0, 5.0), positive(*seconds))),
        // Applied to the allies before compiling them (`aura`).
        Effect::Aura { .. } => {}
        // Compiled after the abilities they change or sit beside (`compile`).
        Effect::Rule(_) | Effect::Triggered { .. } => {}
        Effect::EveryNth { .. }
        | Effect::Stored { .. }
        | Effect::Mark { .. }
        | Effect::Burn { .. }
        | Effect::Magazine { .. } => compile_counted::lower(effect, source, ctx, offense),
        Effect::WhileReady { .. }
        | Effect::Armed { .. }
        | Effect::Proxy { .. }
        | Effect::Echo { .. } => compile_extras::lower(effect, source, ctx, offense),
        other => compile_defense::lower(other, source, ctx, defense),
    }
}
