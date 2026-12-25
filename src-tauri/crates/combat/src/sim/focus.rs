//! Whom people would rather hit, everyone being in reach: whoever hurts a lot. Not whoever falls
//! fast: in real matches the tough take a little more, for being closer. It is read off the sheets
//! once, before the fight, so nobody's target flickers.

use super::constants::{FOCUS_THREAT, MAX_SIDE, MAX_UNITS};
use super::roster::Roster;

/// Damage per second below which someone is no more ignored than that.
const HARMLESS: f64 = 50.0;

/// How attractive each enemy is to each fighter. Only the proportions between enemies matter.
pub(crate) fn pulls(roster: &Roster) -> [[f64; MAX_SIDE]; MAX_UNITS] {
    let mut pulls = [[1.0; MAX_SIDE]; MAX_UNITS];
    for (i, pull) in pulls.iter_mut().enumerate().take(roster.units.len()) {
        for (pull, j) in pull.iter_mut().zip(roster.foes(i)) {
            let hurts = roster.units[j].threat.iter().sum::<f64>() + HARMLESS;
            *pull = (hurts / 100.0).powf(FOCUS_THREAT);
        }
    }
    pulls
}
