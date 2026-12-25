//! The value of one stat of one unit, split into what is fixed and what moves during the fight.

use crate::input::{Scope, Stat, Stats};
use crate::rules::pace::MAX_HASTE;

/// `fixed + missing × (share of health missing) + per_ad × gained AD + per_ap × gained AP`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Value {
    pub fixed: f64,
    pub missing: f64,
    pub per_ad: f64,
    pub per_ap: f64,
    pub dealt: f64,
}

pub(crate) fn value(stats: &Stats, stat: Stat, scope: Scope) -> Value {
    let split = |total: f64, base: f64| match scope {
        Scope::Total => total,
        Scope::Base => base,
        Scope::Bonus => (total - base).max(0.0),
    };
    let fixed = |fixed| Value {
        fixed,
        ..Value::default()
    };
    let health = stats.health;
    match stat {
        Stat::AbilityPower => Value {
            fixed: split(stats.ability_power, 0.0),
            per_ap: f64::from(scope != Scope::Base),
            ..Value::default()
        },
        Stat::AttackDamage => Value {
            fixed: match scope {
                Scope::Total => stats.base_attack_damage + stats.bonus_attack_damage,
                Scope::Base => stats.base_attack_damage,
                Scope::Bonus => stats.bonus_attack_damage,
            },
            per_ad: f64::from(scope != Scope::Base),
            ..Value::default()
        },
        Stat::Armor => fixed(split(stats.armor, stats.base_armor)),
        Stat::MagicResist => fixed(split(stats.magic_resist, stats.base_magic_resist)),
        Stat::Health => fixed(split(health, stats.base_health)),
        Stat::CurrentHealth => Value {
            fixed: health,
            missing: -health,
            ..Value::default()
        },
        Stat::MissingHealth => Value {
            missing: health,
            ..Value::default()
        },
        Stat::CurrentHealthFraction => Value {
            fixed: 1.0,
            missing: -1.0,
            ..Value::default()
        },
        Stat::MissingHealthFraction => Value {
            missing: 1.0,
            ..Value::default()
        },
        Stat::Mana => fixed(split(stats.mana, stats.base_mana)),
        Stat::AttackSpeed => fixed(match scope {
            Scope::Total => stats.attack_speed,
            Scope::Base => stats.attack_speed_ratio,
            Scope::Bonus => stats.bonus_attack_speed,
        }),
        Stat::MoveSpeed => fixed(split(stats.move_speed, stats.base_move_speed)),
        Stat::CritChance => fixed(stats.crit_chance),
        Stat::CritDamage => fixed(stats.crit_damage),
        Stat::Lethality => fixed(stats.lethality),
        Stat::AttackRange => fixed(stats.attack_range),
        Stat::LifeSteal => fixed(stats.life_steal),
        Stat::CooldownMultiplier => fixed(100.0 / (100.0 + stats.ability_haste.min(MAX_HASTE))),
        Stat::DamageDealt => Value {
            dealt: 1.0,
            ..Value::default()
        },
    }
}
