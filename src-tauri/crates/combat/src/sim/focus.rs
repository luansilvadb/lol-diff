//! Whom people would rather hit, everyone being in reach: whoever hurts a lot, or falls fast.
//! It is read off the sheets once, before the fight, so nobody's target flickers.

use super::constants::{FOCUS_THREAT, MAX_SIDE, MAX_UNITS};
use super::roster::Roster;
use crate::rules::mitigation::{effective, multiplier};

/// Damage per second below which someone is no more ignored than that.
const HARMLESS: f64 = 50.0;

/// How attractive each enemy is to each fighter. Only the proportions between enemies matter.
pub(crate) fn pulls(roster: &Roster) -> [[f64; MAX_SIDE]; MAX_UNITS] {
    let mut pulls = [[1.0; MAX_SIDE]; MAX_UNITS];
    let frail = roster.tuning.focus_frail;
    for (i, pull) in pulls.iter_mut().enumerate().take(roster.units.len()) {
        for (pull, j) in pull.iter_mut().zip(roster.foes(i)) {
            let hurts = roster.units[j].threat.iter().sum::<f64>() + HARMLESS;
            *pull = (hurts / 100.0).powf(FOCUS_THREAT);
            if frail != 0.0 {
                *pull *= (1000.0 / lasting(roster, i, j)).powf(frail);
            }
        }
    }
    pulls
}

/// Raw damage of the kinds `i` deals that `j` can take.
fn lasting(roster: &Roster, i: usize, j: usize) -> f64 {
    let (own, target) = (&roster.units[i], &roster.units[j]);
    let stats = &own.stats;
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
    let [physical, spell, pure] = own.threat;
    let all = physical + spell + pure;
    let through = if all > 0.0 {
        (physical * multiplier(armor) + spell * multiplier(magic) + pure) / all
    } else {
        1.0
    };
    target.stats.health / (through * target.defense.take_all).max(0.01)
}
