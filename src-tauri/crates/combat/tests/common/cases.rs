//! The duel the coverage proofs are fought in: rich enough to read every stat.

use combat::{
    Ability, Aim, BoostStat, Control, ControlKind, DamageType, Fighter, Formula, PacketEffect,
    Scope, Slow, Stat, Stats,
};

use super::coverage::Case;
use super::dummy::packet;
use super::{bolt, hurt};

/// Damage that reads every base and bonus part a formula can ask for.
fn reader() -> Ability {
    let mut ability = bolt(DamageType::Magic, 40.0, 4.0, 500.0);
    let base = [
        (Stat::Health, 0.05),
        (Stat::Armor, 1.0),
        (Stat::MagicResist, 1.0),
        (Stat::Mana, 0.2),
        (Stat::MoveSpeed, 0.2),
    ];
    let mut amount = Formula::flat(40.0)
        .plus(Stat::AttackSpeed, Scope::Bonus, 200.0)
        .plus(Stat::AbilityPower, Scope::Total, 0.4);
    for (stat, coef) in base {
        amount = amount.plus(stat, Scope::Base, coef);
    }
    ability.packets[0].amount = amount;
    ability.mana_cost = 70.0;
    ability
}

fn keeper() -> Ability {
    let shield = PacketEffect::Shield {
        seconds: 3.0,
        magic_only: false,
    };
    let quicker = PacketEffect::Boost {
        stat: BoostStat::AttackSpeed,
        seconds: 4.0,
    };
    Ability {
        cooldown: 6.0,
        cast_time: 0.25,
        mana_cost: 60.0,
        packets: vec![
            packet(PacketEffect::Heal, 80.0, Aim::Caster),
            packet(shield, 100.0, Aim::Caster),
            packet(quicker, 0.3, Aim::Caster),
        ],
        ..Ability::default()
    }
}

/// `case` with my skill shot also healing whoever lands it.
pub fn drinking(mut case: Case) -> Case {
    case.0[0].abilities[0].packets.push(packet(PacketEffect::Heal, 200.0, Aim::Caster));
    case
}

/// My side: attacks, casts, heals itself and runs out of mana.
pub fn bruiser() -> Fighter {
    Fighter {
        stats: Stats {
            health: 2000.0,
            armor: 60.0,
            magic_resist: 60.0,
            base_attack_damage: 80.0,
            bonus_attack_damage: 40.0,
            ability_power: 100.0,
            attack_speed: 0.9,
            attack_speed_ratio: 0.65,
            crit_chance: 0.3,
            ability_haste: 10.0,
            lethality: 10.0,
            armor_pen: 0.1,
            magic_pen_flat: 8.0,
            magic_pen: 0.1,
            life_steal: 0.05,
            omnivamp: 0.05,
            tenacity: 0.1,
            slow_resist: 0.1,
            move_speed: 300.0,
            attack_range: 175.0,
            mana: 300.0,
            mana_per_5: 20.0,
            health_per_5: 20.0,
            heal_shield_power: 0.1,
            base_health: 1200.0,
            base_armor: 40.0,
            base_magic_resist: 35.0,
            base_mana: 250.0,
            base_move_speed: 340.0,
            bonus_attack_speed: 0.2,
            ..Stats::default()
        },
        level: 9,
        abilities: vec![reader(), keeper()],
        ..Fighter::default()
    }
}

/// The other side: ranged, hits with everything, stuns, slows and heals.
pub fn foe() -> Fighter {
    let mut fighter = super::ranged(2600.0, 90.0, 0.9, 550.0);
    fighter.stats.armor = 70.0;
    fighter.stats.magic_resist = 50.0;
    fighter.stats.health_per_5 = 20.0;
    // Fast enough to slip away from my slower legs unless something holds it.
    fighter.stats.move_speed = 600.0;
    let mut hold = bolt(DamageType::Magic, 120.0, 5.0, 650.0);
    hold.controls = vec![Control {
        kind: ControlKind::Stun,
        seconds: 0.8,
    }];
    hold.slows = vec![Slow {
        share: 0.4,
        seconds: 2.0,
    }];
    hold.packets.push(hurt(DamageType::True, 30.0));
    hold.packets
        .push(packet(PacketEffect::Heal, 60.0, Aim::Caster));
    fighter.abilities = vec![hold];
    fighter
}

pub fn duel() -> Case {
    (vec![bruiser()], vec![foe()])
}

/// The duel in which I steal life and my first ability is a physical blow.
pub fn thief() -> Case {
    let mut case = duel();
    case.0[0].stats.life_steal = 0.5;
    case.0[0].abilities[0] = super::bolt(combat::DamageType::Physical, 300.0, 3.0, 600.0);
    case
}

/// A key that gives back most of what is taken right after it.
pub fn kept() -> combat::GivesBack {
    let (seconds, first, first_seconds, share) = (3.0, 0.6, 1.0, 0.4);
    combat::GivesBack { seconds, first, first_seconds, share, most: 0.0, back: 1.0 }
}

/// The bruiser shooting from range at a melee chaser: what keeps someone away shows here.
pub fn kite() -> Case {
    let mut mine = bruiser();
    mine.stats.attack_range = 550.0;
    mine.stats.move_speed = 340.0;
    let mut chaser = super::melee(3000.0, 160.0, 1.0);
    chaser.stats.move_speed = 370.0;
    (vec![mine], vec![chaser])
}

/// The duel with an ally on my side and a second enemy.
pub fn pairs() -> Case {
    let ally = super::ranged(1500.0, 90.0, 1.0, 550.0);
    (vec![bruiser(), ally], vec![foe(), foe()])
}
