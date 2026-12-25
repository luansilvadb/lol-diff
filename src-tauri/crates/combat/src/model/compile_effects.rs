//! One arm per `Effect`: each writes only into its own mechanic, so a new one disturbs no other.

use super::amount::Amount;
use super::perks::{Lifeline, Perks, Proc, Stack, Trigger};
use super::sanitize::{number, positive, share};
use crate::input::{Against, Effect, Stats};

pub(crate) fn lower(effect: &Effect, owner: &Stats, level: u8, perks: &mut Perks) {
    let amount = |formula| Amount::from_formula(formula, owner, level);
    let trigger = |below, seconds| Trigger {
        below: share(below),
        seconds: positive(seconds),
    };
    match effect {
        Effect::OnHit { kind, damage } => perks.on_hit[*kind as usize].add(&amount(damage)),
        Effect::AfterCast {
            kind,
            damage,
            cooldown,
        } => {
            let mut proc = Proc {
                recharge: 1.0 / number(*cooldown, 0.25, 1.0e4),
                ..Proc::default()
            };
            proc.damage[*kind as usize] = amount(damage);
            perks.after_cast.push(proc);
        }
        Effect::Stacking {
            per_attack,
            per_second,
            max,
            each,
        } => perks.stacks.push(Stack {
            per_attack: positive(*per_attack),
            per_second: positive(*per_second),
            max: positive(*max),
            each: *each,
        }),
        Effect::Amplify { share, when } => perks.amps.push((number(*share, -0.95, 10.0), *when)),
        Effect::Execute { below } => perks.execute_below = perks.execute_below.max(share(*below)),
        Effect::Shred {
            armor,
            magic_resist,
            max_stacks,
        } => {
            perks.shred_armor = 1.0 - (1.0 - perks.shred_armor) * (1.0 - share(*armor));
            perks.shred_magic = 1.0 - (1.0 - perks.shred_magic) * (1.0 - share(*magic_resist));
            perks.shred_stacks = perks.shred_stacks.max(positive(*max_stacks));
        }
        Effect::Reduce {
            share: cut,
            against,
        } => {
            let left = 1.0 - share(*cut);
            match against {
                Against::All => perks.take_all *= left,
                Against::Attacks => perks.take_attacks *= left,
                Against::Criticals => perks.take_crit *= left,
            }
        }
        Effect::Lifeline {
            below,
            shield,
            heal,
            seconds,
        } => perks.lifelines.push(Lifeline {
            trigger: trigger(*below, *seconds),
            shield: amount(shield),
            heal: amount(heal),
        }),
        Effect::Stasis { below, seconds } => perks.stasis.push(trigger(*below, *seconds)),
        Effect::AntiHeal { seconds } => {
            perks.anti_heal_seconds = perks.anti_heal_seconds.max(positive(*seconds));
        }
        Effect::SlowOnHit {
            share: slow,
            seconds,
        } => {
            let new = (share(*slow), positive(*seconds));
            if perks.slow_on_hit.is_none_or(|old| old < new) {
                perks.slow_on_hit = Some(new);
            }
        }
        Effect::Speed {
            share: extra,
            seconds,
        } => perks
            .speed
            .push((number(*extra, 0.0, 5.0), positive(*seconds))),
        Effect::Revive {
            health_share,
            delay,
        } => perks.revive = Some((trigger(0.0, *delay), share(*health_share))),
        Effect::Reflect {
            kind,
            damage,
            anti_heal_seconds,
        } => {
            perks.reflect[*kind as usize].add(&amount(damage));
            perks.reflect_anti_heal = perks.reflect_anti_heal.max(positive(*anti_heal_seconds));
        }
        // Applied to the allies before compiling them (`aura`).
        Effect::Aura { .. } => {}
    }
}
