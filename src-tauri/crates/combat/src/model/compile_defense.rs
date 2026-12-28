//! One arm per `Effect` that protects.

use super::defense::{Defense, Lifeline, Revive, Stasis};
use super::lower::Against as Ctx;
use super::payload::Hit;
use super::sanitize::{number, positive, share};
use crate::input::{Against, Effect, Rule};

/// How much of something comes back each second; what has no cooldown is always there.
fn recharge(cooldown: f64) -> f64 {
    let cooldown = positive(cooldown);
    if cooldown > 0.0 {
        1.0 / cooldown
    } else {
        f64::INFINITY
    }
}

pub(crate) fn lower(effect: &Effect, source: u8, ctx: &Ctx, defense: &mut Defense) {
    match effect {
        Effect::Reduce {
            share: cut,
            against,
        } => {
            let left = 1.0 - share(*cut);
            match against {
                Against::All => defense.take_all *= left,
                Against::Attacks => defense.take_attacks *= left,
                Against::Criticals => defense.take_crit *= left,
                Against::Physical => defense.take_kind[0] *= left,
                Against::Magic => defense.take_kind[1] *= left,
                Against::MagicAndTrue => {
                    defense.take_kind[1] *= left;
                    defense.take_kind[2] *= left;
                }
                Against::Abilities => defense.take_abilities *= left,
            }
            defense.cuts.push((source, share(*cut)));
        }
        Effect::Lifeline {
            below,
            shield,
            heal,
            seconds,
            magic_only,
            cooldown,
        } => {
            defense.lifelines.push(Lifeline {
                source,
                below: share(*below),
                shield: ctx.amount(shield),
                heal: ctx.amount(heal),
                seconds: number(*seconds, 0.25, 60.0),
                magic_only: *magic_only,
                recharge: recharge(*cooldown),
            });
            // Health gets to the highest line first, and what that does may keep it off the next.
            defense
                .lifelines
                .sort_by(|a, b| b.below.total_cmp(&a.below));
        }
        Effect::Barrier { amount, magic_only } => {
            defense
                .barriers
                .push((source, ctx.amount(amount), *magic_only));
        }
        Effect::SpellShield { cooldown } => {
            defense.spell_shield = defense.spell_shield.max(recharge(*cooldown));
        }
        Effect::Stasis {
            below,
            seconds,
            cooldown,
        } => {
            defense.stasis.push(Stasis {
                source,
                below: share(*below),
                seconds: ctx.felt(number(*seconds, 0.0, 30.0)),
                recharge: recharge(*cooldown),
            });
            defense.stasis.sort_by(|a, b| b.below.total_cmp(&a.below));
        }
        Effect::Undying { seconds, cooldown } => {
            let new = (ctx.felt(number(*seconds, 0.0, 30.0)), recharge(*cooldown));
            // Only one of them holds: the one that does for longer, in fights a minute apart.
            let holds = |(seconds, recharge): (f64, f64)| seconds * (60.0 * recharge).min(1.0);
            if holds(new) > holds(defense.undying) {
                defense.undying = new;
            }
        }
        Effect::Revive {
            health_share,
            delay,
            cooldown,
        }
        | Effect::Rule(Rule::Hatch {
            health_share,
            delay,
            cooldown,
        }) => defense.revives.push(Revive {
            share: share(*health_share),
            delay: ctx.felt(positive(*delay)),
            recharge: recharge(*cooldown),
            exposed: matches!(effect, Effect::Rule(_)),
        }),
        Effect::Reflect {
            kind,
            damage,
            anti_heal_seconds,
        } => {
            let hit = Hit {
                kind: *kind as usize,
                amount: ctx.amount(damage),
                crit: 0.0,
            };
            defense.reflect.push((source, hit));
            defense.reflect_anti_heal = defense
                .reflect_anti_heal
                .max(ctx.felt(positive(*anti_heal_seconds)));
        }
        // The rest hurts and is lowered by `compile_effects`.
        _ => {}
    }
}
