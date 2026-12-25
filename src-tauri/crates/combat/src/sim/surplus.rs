//! What is left when the fight stops: how long a team's remaining health would last against the
//! other team's whole damage. It is what turns "who is left, and with how much" into seconds.

use super::board::Board;
use super::constants::MAX_UNITS;
use super::roster::Roster;
use super::smooth::ramp;
use crate::model::amount::Live;
use crate::rules::mitigation::{effective, multiplier};

/// A guard against endless numbers, far past any real fight: the margin itself is what gets
/// compressed, once both sides are read, so that compression never reorders two purchases.
const LINEAR: f64 = 60.0;

/// Share of full health below which a fighter's barriers count less and less.
const FADING: f64 = 0.1;

/// `health` is each fighter's health at the moment the fight stopped.
pub(crate) fn surplus(
    roster: &Roster,
    board: &Board,
    health: &[f64; MAX_UNITS],
    side: usize,
) -> f64 {
    let mut seconds = 0.0;
    for i in roster.team(side) {
        if health[i] <= 0.0 {
            continue;
        }
        let unit = &roster.units[i];
        let (state, memory) = (&board.state[i], &board.memory[i]);
        // Only what stays counts. Fading shields and heals waiting in reserve pile up the longer a
        // fight lasts, and counting them would make living longer help the enemy.
        // A barrier goes as its holder does: a magic one survives a death by blades, and must not
        // be worth seconds with a hair of health and none without it.
        let standing = ramp(health[i], 0.0, FADING * unit.stats.health);
        let mut left = health[i] + (state.barrier + state.magic_barrier) * standing;
        // Health that has not been given yet still counts, or giving it would be a jump.
        let power = 1.0 + unit.stats.heal_shield_power;
        for (unused, line) in memory.lifelines.iter().zip(&unit.defense.lifelines) {
            let heal = &line.heal;
            left += unused * heal.on(heal.user(&Live::default()), i, 1.0 - line.below) * power;
        }
        if let Some((_, share, _)) = unit.defense.revive {
            left += memory.revive * share * unit.stats.health;
        }
        // The enemy takes them one after another, so their times add up.
        seconds += left / incoming(roster, i);
    }
    saturated(seconds)
}

/// Damage per second the whole enemy team would deal to `i`.
fn incoming(roster: &Roster, i: usize) -> f64 {
    let target = &roster.units[i];
    let through: f64 = roster
        .foes(i)
        .map(|j| {
            let attacker = &roster.units[j];
            let stats = &attacker.stats;
            let armor = effective(
                target.stats.armor,
                0.0,
                0.0,
                stats.armor_pen,
                stats.lethality,
            );
            let magic = effective(
                target.stats.magic_resist,
                0.0,
                0.0,
                stats.magic_pen,
                stats.magic_pen_flat,
            );
            let [physical, spell, pure] = attacker.threat;
            physical * multiplier(armor) + spell * multiplier(magic) + pure
        })
        .sum();
    (through * target.defense.take_all).max(f64::MIN_POSITIVE)
}

/// Keeps a team nobody can hurt from being worth an endless number of seconds.
fn saturated(seconds: f64) -> f64 {
    if seconds <= LINEAR {
        seconds
    } else if seconds.is_finite() {
        let beyond = seconds - LINEAR;
        // Divided first: the product overflows for an enemy that hurts next to nothing.
        LINEAR + LINEAR * (beyond / (beyond + LINEAR))
    } else {
        2.0 * LINEAR
    }
}
