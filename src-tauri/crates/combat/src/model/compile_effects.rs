//! One arm per `Effect` that hurts: each writes only into its own mechanic. Counting mechanics,
//! extra attackers and protections are passed on.

use super::defense::Defense;
use super::lower::Against;
use super::offense::{Offense, PastDeath, Proc, Shred, Stack};
use super::sanitize::{number, positive, share};
use super::sanitize_words::{bonus, condition};
use super::{compile_counted, compile_defense, compile_extras, compile_swap};
use crate::input::{Effect, Rule};
use crate::rules::pace::MAX_ATTACK_SPEED;

pub(crate) fn lower(
    effect: &Effect,
    source: u8,
    ctx: &Against,
    offense: &mut Offense,
    defense: &mut Defense,
) {
    let every = |seconds: f64| 1.0 / number(seconds, 0.25, 1.0e4);
    match effect {
        Effect::OnHit(strike) => {
            let added = ctx
                .hits(std::slice::from_ref(strike))
                .into_iter()
                .map(|hit| (source, hit));
            offense.on_hit.extend(added);
        }
        Effect::AttackIs { hits } => {
            let replaced = ctx.hits(hits).into_iter().map(|hit| (source, hit));
            offense.attack_is.extend(replaced);
        }
        Effect::SecondAttack(second) => compile_swap::lower(second, source, ctx, offense),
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
            source,
            per_attack: positive(*per_attack),
            per_cast: positive(*per_cast),
            per_second: positive(*per_second),
            max: positive(*max),
            each: bonus(each),
            ..Stack::default()
        }),
        Effect::Stacks(stacks) => offense.stacks.push(Stack {
            source,
            per_attack: positive(stacks.per_attack),
            per_hit: positive(stacks.per_hit),
            per_cast: positive(stacks.per_cast),
            abilities: stacks.abilities,
            per_second: positive(stacks.per_second),
            max: positive(stacks.max),
            seconds: ctx.felt(positive(stacks.seconds)),
            each: bonus(&stacks.each),
            at_max: bonus(&stacks.at_max),
            of_first: false,
        }),
        Effect::Reset { by, reset } => offense.resets.push((*by, *reset)),
        Effect::Amplify { share, when } => {
            let share = number(*share, -0.95, 10.0);
            offense.amps.push((source, share, condition(*when)));
        }
        // One ability's execute is worked into that ability (`compile`).
        Effect::Execute {
            below,
            ability: None,
        } => offense.execute = offense.execute.max(number(*below, 0.0, 0.9)),
        Effect::Execute { .. } => {}
        Effect::Shred {
            armor,
            magic_resist,
            max_stacks,
            group,
        } => offense.shred(Shred {
            source,
            armor: share(*armor),
            magic: share(*magic_resist),
            max: positive(*max_stacks),
            group: *group,
        }),
        Effect::AntiHeal { seconds } => {
            offense.anti_heal = offense.anti_heal.max(ctx.felt(positive(*seconds)));
        }
        Effect::SlowOnHit {
            share: slow,
            seconds,
        } => {
            let new = (share(*slow), ctx.felt(positive(*seconds)));
            if offense.slow_on_hit.is_none_or(|old| old < new) {
                offense.slow_on_hit = Some(new);
            }
        }
        Effect::Speed {
            share: extra,
            seconds,
        } => offense
            .speed
            .push((number(*extra, 0.0, 5.0), ctx.felt(positive(*seconds)))),
        Effect::Rule(Rule::PastDeath {
            seconds,
            casts,
            attacks,
            hits,
            attack_speed,
        }) => {
            offense.past_death = Some(PastDeath {
                source,
                seconds: ctx.felt(number(*seconds, 0.0, 30.0)),
                casts: *casts,
                attacks: *attacks,
                hits: ctx.hits(hits),
                attack_speed: attack_speed.map(|speed| number(speed, 0.0, MAX_ATTACK_SPEED)),
            });
        }
        // Applied to the allies before compiling them (`aura`).
        Effect::Aura { .. } => {}
        // A second life, whatever the words it comes in.
        Effect::Rule(Rule::Hatch { .. }) => compile_defense::lower(effect, source, ctx, defense),
        // Compiled after the abilities they change or sit beside (`compile`).
        Effect::Rule(_) | Effect::Triggered { .. } => {}
        Effect::NthBeside(_)
        | Effect::EveryNth { .. }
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
