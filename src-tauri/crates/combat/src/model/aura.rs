//! Auras change the allies' attributes before the fight, so no step has to look them up.

use super::geometry;
use super::modifier::apply;
use super::sanitize::number;
use crate::input::{Bonus, BoostStat, Effect, Fighter, Stats};

/// Everything the other members of `team` grant to the one at `index`.
pub(crate) fn received(team: &[&Fighter], index: usize) -> Bonus {
    let mut total = Bonus::default();
    let stands = |fighter: &Fighter| geometry::stance(&fighter.stats, team.len());
    for (_, ally) in team.iter().enumerate().filter(|(i, _)| *i != index) {
        for effect in &ally.effects {
            if let Effect::Aura { each, radius } = effect {
                let radius = number(*radius, 0.0, 1.0e5);
                let apart = (stands(ally) - stands(team[index])).abs();
                let near = if radius > 0.0 {
                    geometry::beside(radius, number(apart, 0.0, 1.0e5))
                } else {
                    1.0
                };
                add(&mut total, each, near);
            }
        }
    }
    total
}

/// Adds `times` copies of `bonus` to `total`.
pub(crate) fn add(total: &mut Bonus, bonus: &Bonus, times: f64) {
    let f = |value: f64| number(value, -1.0e6, 1.0e6) * times;
    for &(stat, value) in &parts(bonus) {
        apply(total, stat, f(value));
    }
}

/// Every field of a bonus, by the stat it raises.
pub(crate) fn parts(b: &Bonus) -> [(BoostStat, f64); 23] {
    [
        (BoostStat::AttackDamage, b.attack_damage),
        (BoostStat::AbilityPower, b.ability_power),
        (BoostStat::AttackSpeed, b.attack_speed),
        (BoostStat::Armor, b.armor),
        (BoostStat::MagicResist, b.magic_resist),
        (BoostStat::Damage, b.damage_share),
        (BoostStat::MoveSpeed, b.move_speed),
        (BoostStat::HealShieldPower, b.heal_shield_power),
        (BoostStat::DamageReduction, b.damage_reduction),
        (BoostStat::Health, b.health),
        (BoostStat::FlatMoveSpeed, b.flat_move_speed),
        (BoostStat::Lethality, b.lethality),
        (BoostStat::ArmorPen, b.armor_pen),
        (BoostStat::MagicPenFlat, b.magic_pen_flat),
        (BoostStat::MagicPen, b.magic_pen),
        (BoostStat::CritChance, b.crit_chance),
        (BoostStat::CritDamage, b.crit_damage),
        (BoostStat::LifeSteal, b.life_steal),
        (BoostStat::Omnivamp, b.omnivamp),
        (BoostStat::AbilityHaste, b.ability_haste),
        (BoostStat::Tenacity, b.tenacity),
        (BoostStat::SlowResist, b.slow_resist),
        (BoostStat::HealingReceived, b.healing_received),
    ]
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
    out.health += bonus.health;
    out.move_speed += bonus.flat_move_speed;
    out.lethality += bonus.lethality;
    out.armor_pen = stacked(out.armor_pen, bonus.armor_pen);
    out.magic_pen_flat += bonus.magic_pen_flat;
    out.magic_pen = stacked(out.magic_pen, bonus.magic_pen);
    out.crit_chance += bonus.crit_chance;
    out.crit_damage += bonus.crit_damage;
    out.life_steal += bonus.life_steal;
    out.omnivamp += bonus.omnivamp;
    out.ability_haste += bonus.ability_haste;
    out.tenacity = stacked(out.tenacity, bonus.tenacity);
    out.slow_resist = stacked(out.slow_resist, bonus.slow_resist);
    out.healing_received += bonus.healing_received;
    out
}

/// Two shares of the same kind of penetration or resistance multiply what is left.
pub(crate) fn stacked(one: f64, two: f64) -> f64 {
    1.0 - (1.0 - one) * (1.0 - two)
}
