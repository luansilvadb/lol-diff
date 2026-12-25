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

/// Just inside attack range.
pub(crate) fn stance(stats: &Stats) -> f64 {
    (stats.attack_range - 10.0).max(0.0)
}
