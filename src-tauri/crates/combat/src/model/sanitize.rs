//! Makes any input safe to simulate: no NaN, no infinity, no impossible body.

use crate::input::Stats;
use crate::rules::pace::MAX_ATTACK_SPEED;

/// Larger than anything in the game, small enough that products stay finite.
const HUGE: f64 = 1.0e7;

pub(crate) fn number(value: f64, low: f64, high: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        low.max(0.0)
    }
}

pub(crate) fn positive(value: f64) -> f64 {
    number(value, 0.0, HUGE)
}

pub(crate) fn share(value: f64) -> f64 {
    number(value, 0.0, 1.0)
}

/// Coefficients may be negative; they only have to be finite and small enough to multiply.
pub(crate) fn coef(value: f64) -> f64 {
    number(value, -HUGE, HUGE)
}

pub(crate) fn stats(raw: &Stats) -> Stats {
    Stats {
        health: number(raw.health, 1.0, HUGE),
        armor: number(raw.armor, -HUGE, HUGE),
        magic_resist: number(raw.magic_resist, -HUGE, HUGE),
        base_attack_damage: positive(raw.base_attack_damage),
        bonus_attack_damage: positive(raw.bonus_attack_damage),
        ability_power: positive(raw.ability_power),
        attack_speed: number(raw.attack_speed, 0.0, MAX_ATTACK_SPEED),
        attack_speed_ratio: positive(raw.attack_speed_ratio),
        crit_chance: share(raw.crit_chance),
        crit_damage: number(raw.crit_damage, 1.0, 10.0),
        even_crits: raw.even_crits,
        ability_haste: positive(raw.ability_haste),
        lethality: positive(raw.lethality),
        armor_pen: share(raw.armor_pen),
        magic_pen_flat: positive(raw.magic_pen_flat),
        magic_pen: share(raw.magic_pen),
        life_steal: share(raw.life_steal),
        omnivamp: share(raw.omnivamp),
        tenacity: number(raw.tenacity, -1.0, 1.0),
        slow_resist: share(raw.slow_resist),
        move_speed: positive(raw.move_speed),
        attack_range: number(raw.attack_range, 0.0, 5000.0),
        mana: positive(raw.mana),
        mana_per_5: positive(raw.mana_per_5),
        health_per_5: positive(raw.health_per_5),
        heal_shield_power: positive(raw.heal_shield_power),
        healing_received: number(raw.healing_received, -1.0, 10.0),
        base_health: positive(raw.base_health),
        base_armor: number(raw.base_armor, -HUGE, HUGE),
        base_magic_resist: number(raw.base_magic_resist, -HUGE, HUGE),
        base_mana: positive(raw.base_mana),
        base_move_speed: positive(raw.base_move_speed),
        bonus_attack_speed: positive(raw.bonus_attack_speed),
    }
}
