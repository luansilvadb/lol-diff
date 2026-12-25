//! Rough damage per second of one fighter if it were left to work: what makes it worth focusing,
//! and what turns leftover health into seconds. Stacks count as full, since whoever keeps
//! fighting keeps stacking.

use super::amount::{Amount, Gained, Hit};
use super::aura;
use super::cast::{Cast, Damage};
use super::perks::Perks;
use crate::input::{Bonus, Stats};
use crate::rules::pace;

/// A typical victim, used only to weigh formulas that read the target.
const TYPICAL_HEALTH: (f64, f64) = (2000.0, 1500.0);

/// Damage per second of each damage type.
pub(super) fn by_type(stats: &Stats, perks: &Perks, casts: &[Cast]) -> [f64; 3] {
    let mut full = Bonus::default();
    let mut stacks = 0.0;
    for stack in &perks.stacks {
        aura::add(&mut full, &stack.each, stack.max);
        stacks += stack.max;
    }
    let gained = Gained {
        ad: full.attack_damage,
        ap: full.ability_power,
        stacks,
    };
    let total_ad = stats.base_attack_damage + stats.bonus_attack_damage + gained.ad;
    let swing = total_ad * (1.0 + stats.crit_chance * (stats.crit_damage - 1.0));
    let speed = pace::attack_speed(
        stats.attack_speed,
        stats.attack_speed_ratio,
        full.attack_speed,
    );
    let mut threat = [0, 1, 2].map(|kind| speed * worth(&perks.on_hit[kind], &gained));
    threat[0] += speed * swing;
    for cast in casts {
        for (kind, sum) in threat.iter_mut().enumerate() {
            *sum += (worth(&cast.damage[kind], &gained)
                + worth(&cast.over_time[kind], &gained)
                + cast.attacks * worth(&cast.on_attacks[kind], &gained))
                * cast.recharge;
        }
    }
    threat
}

/// One use of each type of `damage`, added up.
pub(super) fn typical(damage: &Damage) -> f64 {
    let none = Gained::default();
    damage.iter().map(|amount| worth(amount, &none)).sum()
}

fn worth(amount: &Amount, gained: &Gained) -> f64 {
    let hit: Hit = amount.resolve(gained);
    hit.on(TYPICAL_HEALTH.0, TYPICAL_HEALTH.1)
}
