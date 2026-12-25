//! Every field of a packet and every number of its aim is read.

mod common;

use combat::{Aim, DamageType, Delivery, Formula, Packet, PacketEffect};
use common::coverage::{all_matter, in_cast, pairs, Case};
use common::dummy::packet;

/// A team of two with wounds to heal.
fn hurt_team() -> Case {
    let mut case = pairs();
    case.0[0].abilities.truncate(1);
    case.0[0].abilities[0].mana_cost = 0.0;
    case.0[0].current_health = Some(1200.0);
    case.0[1].current_health = Some(700.0);
    case
}

#[test]
fn every_aim_reads_its_reach() {
    let base = hurt_team();
    let hit = |aim| packet(PacketEffect::Damage(DamageType::True), 200.0, aim);
    let against = |name: &str, first: Aim, second: Aim| {
        let (_, _, without) = in_cast(name, &base, hit(first));
        let (_, _, with) = in_cast(name, &base, hit(second));
        (name.to_string(), without, with)
    };
    let around = |radius| Aim::Around { radius };
    let splash = |targets| Aim::Splash { targets };
    all_matter(&[
        against("around: radius", around(0.0), around(2000.0)),
        against("splash: targets", splash(0.0), splash(2.0)),
    ]);
}

#[test]
fn every_field_of_a_packet_matters() {
    let base = hurt_team();
    let plain = Packet {
        effect: PacketEffect::Damage(DamageType::Magic),
        amount: Formula::flat(200.0),
        delivery: Delivery::Instant,
        aim: Aim::Enemy,
        crit: false,
    };
    let against = |name: &str, other: Packet| {
        let (_, _, with) = in_cast(name, &base, other);
        let (_, _, without) = in_cast(name, &base, plain.clone());
        (name.to_string(), without, with)
    };
    let mut critical = base.clone();
    critical.0[0].stats.crit_chance = 0.6;
    let crit = Packet {
        crit: true,
        ..plain.clone()
    };
    let (_, _, sharp) = in_cast("crit", &critical, crit);
    let (_, _, blunt) = in_cast("crit", &critical, plain.clone());
    let pure = Packet {
        effect: PacketEffect::Damage(DamageType::True),
        ..plain.clone()
    };
    let bigger = Packet {
        amount: Formula::flat(400.0),
        ..plain.clone()
    };
    let slow = Packet {
        delivery: Delivery::OverTime { seconds: 8.0 },
        ..plain.clone()
    };
    let turned = Packet {
        aim: Aim::Caster,
        ..plain.clone()
    };
    all_matter(&[
        against("effect", pure),
        against("amount", bigger),
        against("delivery", slow),
        against("aim", turned),
        ("crit".to_string(), blunt, sharp),
    ]);
}
