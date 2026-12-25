//! What is left when the fight stops: how long a team's remaining health would last against the
//! other team's whole damage. It is what turns "who is left, and with how much" into seconds.

use super::roster::{Board, Roster};
use crate::rules::mitigation::{effective, multiplier};

/// Up to here a surplus is exact; beyond it, it grows ever slower towards twice this.
const LINEAR: f64 = 20.0;

pub(crate) fn surplus(roster: &Roster, board: &Board, side: usize) -> f64 {
    let mut seconds = 0.0;
    for i in roster.team(side) {
        let state = &board.state[i];
        let health = state.health + state.revive_health + state.shield.iter().sum::<f64>();
        if health <= 0.0 {
            continue;
        }
        // The enemy takes them one after another, so their times add up.
        seconds += health / incoming(roster, i);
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
    (through * target.perks.take_all).max(f64::MIN_POSITIVE)
}

/// Keeps a team nobody can hurt from being worth an endless number of seconds, without ever making
/// more health worth nothing.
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
