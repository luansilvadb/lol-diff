//! The abilities a drawn fighter can have.

use combat::{
    Ability, Aim, AllyPick, Channel, Control, ControlKind, DamageType, Delivery, Formula, Packet,
    PacketEffect, Recast, Scope, Shape, Slow, Stat,
};

use super::raises::raise;
use super::rng::Rng;

pub fn kind(rng: &mut Rng) -> DamageType {
    [DamageType::Physical, DamageType::Magic, DamageType::True][rng.below(3)]
}

pub fn formula(rng: &mut Rng) -> Formula {
    let flat = rng.range(20.0, 250.0);
    let bonus_ad = rng.range(0.0, 0.8);
    let ability_power = rng.range(0.0, 0.7);
    let formula = Formula::flat(flat)
        .plus(Stat::AttackDamage, Scope::Bonus, bonus_ad)
        .plus(Stat::AbilityPower, Scope::Total, ability_power);
    if rng.chance(0.2) {
        formula.plus_target(Stat::Health, Scope::Total, 0.05)
    } else {
        formula
    }
}

fn packet(rng: &mut Rng) -> Packet {
    if rng.chance(0.15) {
        return raise(rng);
    }
    let (effect, aim) = match rng.below(10) {
        0 => (PacketEffect::Heal, Aim::Caster),
        1 => (
            PacketEffect::Shield {
                seconds: 2.5,
                magic_only: false,
            },
            Aim::Caster,
        ),
        2 => (PacketEffect::Heal, Aim::Ally(AllyPick::Neediest)),
        3 => (
            PacketEffect::Shield {
                seconds: 2.0,
                magic_only: false,
            },
            Aim::Ally(AllyPick::Strongest),
        ),
        _ => (PacketEffect::Damage(kind(rng)), Aim::Enemy),
    };
    let delivery = match rng.below(8) {
        0 => Delivery::OverTime { seconds: 3.0 },
        1 => Delivery::NextAttacks { attacks: 2.0 },
        _ => Delivery::Instant,
    };
    Packet {
        effect,
        amount: formula(rng),
        delivery,
        aim,
        crit: rng.chance(0.1),
    }
}

fn hurt(rng: &mut Rng) -> Packet {
    Packet {
        effect: PacketEffect::Damage(kind(rng)),
        amount: formula(rng),
        delivery: Delivery::Instant,
        aim: Aim::Enemy,
        crit: false,
    }
}

pub fn ability(rng: &mut Rng) -> Ability {
    let control = rng.chance(0.3).then(|| Control {
        kind: [
            ControlKind::Stun,
            ControlKind::Airborne,
            ControlKind::Root,
            ControlKind::Silence,
        ][rng.below(4)],
        seconds: rng.range(0.5, 1.75),
    });
    let mut ability = Ability {
        cooldown: rng.range(4.0, 20.0),
        charges: 1 + u8::from(rng.chance(0.1)) * 2,
        mana_cost: rng.range(0.0, 90.0),
        cast_time: rng.range(0.0, 0.5),
        range: rng.range(300.0, 900.0),
        projectile_speed: if rng.chance(0.5) { 1600.0 } else { 0.0 },
        shape: if rng.chance(0.3) {
            Shape::Area { targets: 3.0 }
        } else {
            Shape::Single
        },
        packets: (0..1 + rng.below(2)).map(|_| packet(rng)).collect(),
        controls: control.into_iter().collect(),
        slows: rng
            .chance(0.2)
            .then(|| Slow {
                share: rng.range(0.2, 0.6),
                seconds: 1.5,
            })
            .into_iter()
            .collect(),
        dash: if rng.chance(0.2) {
            rng.range(200.0, 450.0)
        } else {
            0.0
        },
        on_hit: if rng.chance(0.15) { 1.0 } else { 0.0 },
        resets_attack: rng.chance(0.1),
        recast: rng.chance(0.1).then(|| Recast {
            times: 1,
            packets: vec![hurt(rng)],
        }),
        channel: rng.chance(0.08).then_some(Channel {
            seconds: 2.5,
            per_second: 3.0,
            on_hit: 0.3,
            replaces_attacks: true,
        }),
        ..Ability::default()
    };
    // What flies can be walked out of, by a width told from what was already drawn.
    ability.aimed = ability.projectile_speed > 0.0;
    ability.width = 0.15 * ability.range;
    ability
}
