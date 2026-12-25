//! The abilities a drawn fighter can have.

use combat::{
    Ability, Aim, AllyPick, Control, ControlKind, DamageType, Delivery, Formula, Packet,
    PacketEffect, Shape, Slow,
};

use super::rng::Rng;

pub fn kind(rng: &mut Rng) -> DamageType {
    [DamageType::Physical, DamageType::Magic, DamageType::True][rng.below(3)]
}

pub fn formula(rng: &mut Rng) -> Formula {
    Formula {
        flat: rng.range(20.0, 250.0),
        bonus_ad: rng.range(0.0, 0.8),
        ability_power: rng.range(0.0, 0.7),
        target_max_health: if rng.chance(0.2) { 0.05 } else { 0.0 },
        ..Formula::default()
    }
}

fn packet(rng: &mut Rng) -> Packet {
    let (effect, aim) = match rng.below(10) {
        0 => (PacketEffect::Heal, Aim::Caster),
        1 => (PacketEffect::Shield { seconds: 2.5 }, Aim::Caster),
        2 => (PacketEffect::Heal, Aim::Ally(AllyPick::Neediest)),
        3 => (
            PacketEffect::Shield { seconds: 2.0 },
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
    Ability {
        cooldown: rng.range(4.0, 20.0),
        charges: 1,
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
        control,
        slow: rng.chance(0.2).then(|| Slow {
            share: rng.range(0.2, 0.6),
            seconds: 1.5,
        }),
        dash: if rng.chance(0.2) {
            rng.range(200.0, 450.0)
        } else {
            0.0
        },
    }
}
