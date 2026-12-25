//! Auras change the allies' attributes before the fight, so no step has to look them up.

use super::sanitize::number;
use crate::input::{Bonus, Effect, Fighter, Stats};

/// Everything the other members of `team` grant to the one at `index`.
pub(crate) fn received(team: &[&Fighter], index: usize) -> Bonus {
    let mut total = Bonus::default();
    for (_, ally) in team.iter().enumerate().filter(|(i, _)| *i != index) {
        for effect in &ally.effects {
            if let Effect::Aura { each } = effect {
                add(&mut total, each, 1.0);
            }
        }
    }
    total
}

/// Adds `times` copies of `bonus` to `total`.
pub(crate) fn add(total: &mut Bonus, bonus: &Bonus, times: f64) {
    let f = |value: f64| number(value, -1.0e6, 1.0e6) * times;
    total.attack_damage += f(bonus.attack_damage);
    total.ability_power += f(bonus.ability_power);
    total.attack_speed += f(bonus.attack_speed);
    total.armor += f(bonus.armor);
    total.magic_resist += f(bonus.magic_resist);
    total.damage_share += f(bonus.damage_share);
    total.move_speed += f(bonus.move_speed);
    total.heal_shield_power += f(bonus.heal_shield_power);
    total.damage_reduction += f(bonus.damage_reduction);
}

/// The attributes once a lasting bonus is part of them.
pub(crate) fn boosted(stats: &Stats, bonus: &Bonus) -> Stats {
    let mut out = *stats;
    out.bonus_attack_damage += bonus.attack_damage;
    out.ability_power += bonus.ability_power;
    out.attack_speed += bonus.attack_speed * out.attack_speed_ratio;
    out.bonus_attack_speed += bonus.attack_speed;
    out.armor += bonus.armor;
    out.magic_resist += bonus.magic_resist;
    out.move_speed *= 1.0 + bonus.move_speed;
    out.heal_shield_power += bonus.heal_shield_power;
    out
}
