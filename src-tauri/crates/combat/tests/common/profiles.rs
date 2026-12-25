//! Five made-up roles with mid-game numbers, and what 1000 gold of plain components buys.

use combat::{
    Ability, Aim, AllyPick, Control, ControlKind, DamageType, Fighter, Formula, PacketEffect,
    Scope, Shape, Stat, Stats,
};

use super::dummy::packet;
use super::{bolt, Purchase};

/// A skill shot: damage that grows with bonus attack damage and ability power.
pub fn shot(kind: DamageType, flat: f64, (ad, ap): (f64, f64), cooldown: f64) -> Ability {
    let mut ability = bolt(kind, flat, cooldown, 900.0);
    ability.packets[0].amount = Formula::flat(flat)
        .plus(Stat::AttackDamage, Scope::Bonus, ad)
        .plus(Stat::AbilityPower, Scope::Total, ap);
    ability.projectile_speed = 1600.0;
    aim(&mut ability);
    ability
}

/// The one line a version without skill shots leaves out.
fn aim(ability: &mut Ability) {
    ability.aimed = true;
    ability.width = 120.0;
}

/// The same damage on a chosen target, in `range`.
pub fn blow(kind: DamageType, flat: f64, ratios: (f64, f64), cooldown: f64, range: f64) -> Ability {
    let mut ability = shot(kind, flat, ratios, cooldown);
    ability.projectile_speed = 0.0;
    ability.aimed = false;
    ability.range = range;
    ability
}

fn body(health: f64, armor: f64, magic_resist: f64, range: f64) -> Stats {
    Stats {
        health,
        armor,
        magic_resist,
        base_attack_damage: 85.0,
        attack_speed: 0.7,
        attack_speed_ratio: 0.65,
        move_speed: 375.0,
        attack_range: range,
        health_per_5: 10.0,
        ..Stats::default()
    }
}

fn fighter(stats: Stats, abilities: Vec<Ability>) -> Fighter {
    Fighter {
        stats,
        level: 11,
        abilities,
        ..Fighter::default()
    }
}

/// Shoots from behind the front line; nearly all its damage is attacks.
pub fn marksman() -> Fighter {
    let mut stats = body(1900.0, 70.0, 45.0, 575.0);
    (stats.bonus_attack_damage, stats.attack_speed) = (95.0, 1.2);
    stats.crit_chance = 0.45;
    let mut roll = blow(DamageType::Physical, 30.0, (0.3, 0.0), 14.0, 575.0);
    roll.packets
        .push(packet(PacketEffect::Retreat, 250.0, Aim::Caster));
    let shot = shot(DamageType::Physical, 120.0, (0.9, 0.0), 8.0);
    fighter(stats, vec![shot, roll])
}

/// One rotation of four spells, most of them skill shots, then a wait.
pub fn mage() -> Fighter {
    let mut stats = body(1900.0, 60.0, 45.0, 525.0);
    (stats.ability_power, stats.base_attack_damage) = (320.0, 65.0);
    stats.magic_pen_flat = 15.0;
    let main = shot(DamageType::Magic, 190.0, (0.0, 0.75), 6.0);
    let mut hold = shot(DamageType::Magic, 120.0, (0.0, 0.6), 11.0);
    hold.controls = vec![Control {
        kind: ControlKind::Root,
        seconds: 1.5,
    }];
    let mut field = shot(DamageType::Magic, 130.0, (0.0, 0.65), 9.0);
    field.shape = Shape::Area { targets: 2.0 };
    let finisher = blow(DamageType::Magic, 250.0, (0.0, 0.9), 80.0, 600.0);
    fighter(stats, vec![main, hold, field, finisher])
}

/// Stands in front: tough, with a dash and steady but modest damage.
pub fn bruiser() -> Fighter {
    let mut stats = body(2900.0, 125.0, 75.0, 175.0);
    (stats.bonus_attack_damage, stats.attack_speed) = (45.0, 0.9);
    let mut leap = blow(DamageType::Physical, 80.0, (0.6, 0.0), 10.0, 175.0);
    leap.dash = 350.0;
    let mut cut = blow(DamageType::Physical, 90.0, (0.8, 0.0), 6.0, 250.0);
    cut.packets
        .push(packet(PacketEffect::Heal, 90.0, Aim::Caster));
    fighter(stats, vec![leap, cut])
}

/// Hurts little, catches people and shields whoever is in trouble.
pub fn protector() -> Fighter {
    let mut stats = body(2600.0, 130.0, 80.0, 150.0);
    (stats.base_attack_damage, stats.ability_power) = (70.0, 40.0);
    let mut hook = shot(DamageType::Magic, 120.0, (0.0, 0.5), 13.0);
    hook.controls = vec![Control {
        kind: ControlKind::Airborne,
        seconds: 1.0,
    }];
    let shield = PacketEffect::Shield {
        seconds: 3.0,
        magic_only: false,
    };
    let mut cover = bolt(DamageType::Magic, 0.0, 11.0, 800.0);
    cover.packets = vec![packet(shield, 260.0, Aim::Ally(AllyPick::Neediest))];
    fighter(stats, vec![hook, cover])
}

/// Jumps on one person and hurts at once.
pub fn assassin() -> Fighter {
    let mut stats = body(2200.0, 85.0, 50.0, 150.0);
    (stats.bonus_attack_damage, stats.attack_speed) = (120.0, 0.85);
    stats.lethality = 18.0;
    let mut jump = blow(DamageType::Physical, 130.0, (0.8, 0.0), 9.0, 150.0);
    jump.dash = 500.0;
    let burst = blow(DamageType::Physical, 200.0, (1.1, 0.0), 12.0, 300.0);
    fighter(stats, vec![jump, burst])
}

pub fn five() -> Vec<Fighter> {
    vec![marksman(), mage(), bruiser(), protector(), assassin()]
}

/// 1000 gold of each plain component.
pub const HEALTH: Purchase = ("health", |f| f.stats.health += 374.5);
pub const DAMAGE: Purchase = ("attack damage", |f| f.stats.bonus_attack_damage += 28.6);
pub const POWER: Purchase = ("ability power", |f| f.stats.ability_power += 50.0);
pub const ARMOR: Purchase = ("armor", |f| f.stats.armor += 50.0);
pub const RESIST: Purchase = ("magic resist", |f| f.stats.magic_resist += 50.0);
pub const TEMPO: Purchase = ("attack speed", |f| {
    f.stats.attack_speed += 0.4 * f.stats.attack_speed_ratio;
    f.stats.bonus_attack_speed += 0.4;
});
pub const SPEED: Purchase = ("move speed", |f| f.stats.move_speed += 83.3);
