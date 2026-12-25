//! One arm per `Effect` that protects.

use super::defense::{Defense, Lifeline};
use super::lower::Against as Ctx;
use super::payload::Hit;
use super::sanitize::{number, positive, share};
use crate::input::{Against, Effect};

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
        } => defense.lifelines.push(Lifeline {
            source,
            below: share(*below),
            shield: ctx.amount(shield),
            heal: ctx.amount(heal),
            seconds: number(*seconds, 0.25, 60.0),
            magic_only: *magic_only,
        }),
        Effect::Barrier { amount, magic_only } => {
            defense
                .barriers
                .push((source, ctx.amount(amount), *magic_only));
        }
        Effect::SpellShield => {
            defense.spell_shields = 1.0;
            defense.spell_shield_source = source;
        }
        Effect::Stasis { below, seconds } => {
            defense
                .stasis
                .push((source, share(*below), number(*seconds, 0.0, 30.0)));
        }
        Effect::Undying { seconds } => {
            defense.undying = defense.undying.max(number(*seconds, 0.0, 30.0));
            defense.undying_source = source;
        }
        Effect::Revive {
            health_share,
            delay,
        } => defense.revive = Some((source, share(*health_share), positive(*delay))),
        Effect::Reflect {
            kind,
            damage,
            anti_heal_seconds,
        } => {
            let hit = Hit {
                kind: *kind as usize,
                amount: ctx.amount(damage),
            };
            defense.reflect.push((source, hit));
            defense.reflect_anti_heal = defense.reflect_anti_heal.max(positive(*anti_heal_seconds));
        }
        // The rest hurts and is lowered by `compile_effects`.
        _ => {}
    }
}
