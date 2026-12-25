//! Where a fighter wants to stand. None of it depends on damage or toughness, so buying those
//! never moves anyone.

use super::sanitize::number;
use crate::input::Stats;

/// Range up to which a fighter is front line, and the band over which that fades out. Real melee
/// champions sit well below it and real ranged ones well above, so buying range moves nobody.
const FRONT_RANGE: f64 = 250.0;
const FRONT_FADE: f64 = 150.0;

pub(crate) fn front(stats: &Stats) -> f64 {
    number(
        (FRONT_RANGE + FRONT_FADE - stats.attack_range) / FRONT_FADE,
        0.0,
        1.0,
    )
}

/// Units to either side over which a team spreads out in a fight.
const SPREAD: f64 = 500.0;

/// The chance that someone standing `apart` from the middle of an area, going by how far each is
/// from the enemy alone, is inside of its `radius`: they are also some way to the side.
pub(crate) fn beside(radius: f64, apart: f64) -> f64 {
    ((radius - apart) / SPREAD).clamp(0.0, 1.0)
}

/// How far from the enemy the ranged of a team keep. People fight beside their team: whoever
/// reaches farther than the rest hits deeper from the same line instead of standing behind it,
/// where the enemies would only turn to the others. Nearly every ranged champion reaches this far.
const LINE: f64 = 450.0;

/// Just inside attack range; in a `team`, no farther than its line.
pub(crate) fn stance(stats: &Stats, team: usize) -> f64 {
    let far = (stats.attack_range - 10.0).max(0.0);
    if team > 1 {
        far.min(LINE)
    } else {
        far
    }
}
