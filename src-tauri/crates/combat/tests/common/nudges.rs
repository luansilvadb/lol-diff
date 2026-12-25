//! Every attribute raised by 1%, and the purchases that should never turn against the buyer.

use combat::Stats;

pub type Change = (&'static str, fn(&mut Stats));

/// 1% of what the fighter already has, attribute by attribute.
pub const NUDGES: [Change; 18] = [
    ("health", |s| s.health *= 1.01),
    ("armor", |s| s.armor *= 1.01),
    ("magic resist", |s| s.magic_resist *= 1.01),
    ("base ad", |s| s.base_attack_damage *= 1.01),
    ("bonus ad", |s| s.bonus_attack_damage *= 1.01),
    ("ability power", |s| s.ability_power *= 1.01),
    ("attack speed", |s| s.attack_speed *= 1.01),
    ("crit chance", |s| s.crit_chance *= 1.01),
    ("haste", |s| s.ability_haste *= 1.01),
    ("lethality", |s| s.lethality *= 1.01),
    ("armor pen", |s| s.armor_pen *= 1.01),
    ("magic pen", |s| s.magic_pen *= 1.01),
    ("life steal", |s| s.life_steal *= 1.01),
    ("tenacity", |s| s.tenacity *= 1.01),
    ("move speed", |s| s.move_speed *= 1.01),
    ("range", |s| s.attack_range *= 1.01),
    ("mana", |s| s.mana *= 1.01),
    ("heal power", |s| s.heal_shield_power *= 1.01),
];

pub const ARMOR: Change = ("armor", |s| s.armor += 30.0);
pub const MAGIC_RESIST: Change = ("magic resist", |s| s.magic_resist += 30.0);

pub const PURCHASES: [Change; 7] = [
    ("health", |s| s.health += 200.0),
    ("attack damage", |s| s.bonus_attack_damage += 20.0),
    ("ability power", |s| s.ability_power += 40.0),
    ("attack speed", |s| s.attack_speed += 0.1),
    ("move speed", |s| s.move_speed += 20.0),
    ("haste", |s| s.ability_haste += 10.0),
    ("range", |s| s.attack_range += 50.0),
];
