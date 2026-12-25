//! A formula worked out here and now, for what the simulator takes as a plain number: seconds,
//! cooldowns, the size of a slow, a lasting stat.

use combat::Stats;
use gamedata::kit::{Factor, Formula, Scope, Stat, StatRef};

use crate::context::{ordinary, Ctx};
use crate::guess;

/// Share of health missing assumed of whoever a number depends on.
const MISSING: f64 = 0.4;
/// Critical damage every champion has; what is above it is a bonus.
pub(super) const BASE_CRIT_DAMAGE: f64 = 2.0;

/// `rank` starts at 1. Reads the final stats only when the formula does.
pub(crate) fn number(ctx: &Ctx, formula: &Formula, rank: u8) -> f64 {
    let value = formula.value(rank, ctx.who.level, &|factor| match factor {
        Factor::Stat(of) if of.target => own(&ordinary(), of),
        Factor::Stat(of) => own(&ctx.stats(), of),
        Factor::Stacks(name) => ctx.who.count(name).or_else(|| of_gear(ctx, name)).unwrap_or(0.0),
        Factor::Part(_) => 1.0,
    });
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

/// The figures of the gear that formulas name as if they were counts.
pub(super) fn of_gear(ctx: &Ctx, name: &str) -> Option<f64> {
    match name {
        "ManaSpent" => Some(ctx.who.casts.mana_cost),
        "CurrentMana" => Some(ctx.stats().mana),
        "BaseManaRegenPercent" => Some(ctx.known().mana_regen),
        "HealShieldPower" => Some(ctx.stats().heal_shield_power),
        // Per second of being hurt, which is how often what reads it goes off.
        "DamageTaken" => Some(ctx.stats().health * guess::HEALTH_LOST_PER_SECOND),
        "NewShieldAmount" => Some(ctx.stats().health * guess::SHIELD_OF_HEALTH),
        "SoulCharges" => Some(guess::STORED_AT_LEVEL_1 + guess::STORED_PER_LEVEL * f64::from(ctx.who.level)),
        // Any other name in an item is that of its own growth.
        _ => ctx.counts_units().then(|| ctx.units()),
    }
}

/// The value of a stat of a fighter with `stats`.
pub(crate) fn own(stats: &Stats, of: &StatRef) -> f64 {
    let split = |total: f64, base: f64| match of.scope {
        Scope::Total => total,
        Scope::Base => base,
        Scope::Bonus => (total - base).max(0.0),
    };
    match of.stat {
        Stat::AbilityPower => split(stats.ability_power, 0.0),
        Stat::AttackDamage => split(stats.base_attack_damage + stats.bonus_attack_damage, stats.base_attack_damage),
        Stat::Armor => split(stats.armor, stats.base_armor),
        Stat::MagicResist => split(stats.magic_resist, stats.base_magic_resist),
        Stat::Health => split(stats.health, stats.base_health),
        Stat::CurrentHealth => stats.health * (1.0 - MISSING),
        Stat::MissingHealth => stats.health * MISSING,
        Stat::CurrentHealthFraction => 1.0 - MISSING,
        Stat::MissingHealthFraction => MISSING,
        Stat::Mana => split(stats.mana, stats.base_mana),
        Stat::AttackSpeed => match of.scope {
            Scope::Total => stats.attack_speed,
            Scope::Base => stats.attack_speed_ratio,
            Scope::Bonus => stats.bonus_attack_speed,
        },
        Stat::MoveSpeed => split(stats.move_speed, stats.base_move_speed),
        Stat::CritChance => stats.crit_chance,
        Stat::CritDamage => split(stats.crit_damage, BASE_CRIT_DAMAGE),
        Stat::Lethality => stats.lethality,
        Stat::AttackRange => stats.attack_range,
        Stat::LifeSteal => stats.life_steal,
        Stat::CooldownMultiplier => 100.0 / (100.0 + stats.ability_haste.min(combat::pace::MAX_HASTE)),
        Stat::DamageDealt => 0.0,
    }
}
