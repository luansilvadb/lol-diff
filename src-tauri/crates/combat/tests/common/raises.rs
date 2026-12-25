//! The temporary boosts, states and cuts of resistance a drawn ability can give.

use combat::{
    Aim, AllyPick, BoostStat, Delivery, Formula, Packet, PacketEffect, Resist, StateKind,
};

use super::rng::Rng;

/// A temporary boost, state or cut of resistance.
pub fn raise(rng: &mut Rng) -> Packet {
    let seconds = rng.range(1.5, 5.0);
    let boost = |stat| PacketEffect::Boost { stat, seconds };
    let (effect, amount, aim) = match rng.below(8) {
        0 => (boost(BoostStat::AttackDamage), 40.0, Aim::Caster),
        1 => (boost(BoostStat::AttackSpeed), 0.3, Aim::Caster),
        2 => (boost(BoostStat::MoveSpeed), 0.2, Aim::Caster),
        3 => (boost(BoostStat::Armor), 40.0, Aim::Ally(AllyPick::All)),
        4 => (boost(BoostStat::DamageReduction), 0.25, Aim::Caster),
        5 => (
            boost(BoostStat::AbilityPower),
            60.0,
            Aim::Ally(AllyPick::Strongest),
        ),
        6 => (
            PacketEffect::Reduction {
                stat: Resist::Armor,
                seconds,
            },
            0.2,
            Aim::Enemy,
        ),
        _ => (
            PacketEffect::State {
                kind: StateKind::Invulnerable,
                seconds: 1.0,
            },
            0.0,
            Aim::Caster,
        ),
    };
    Packet {
        effect,
        amount: Formula::flat(amount),
        delivery: Delivery::Instant,
        aim,
        crit: false,
    }
}
