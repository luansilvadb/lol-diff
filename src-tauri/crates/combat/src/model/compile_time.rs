//! When what an ability does lands, against the moment it is used.

use crate::input::{Ability, Delivery};
use crate::sim::constants::WINDOW;

/// Seconds of its own cast over which something lands: what is spread over the channel itself starts
/// with it, or as long before its end as it takes, and does not wait for the channel to be over.
pub(crate) fn during(ability: &Ability, cast_time: f64) -> f64 {
    let spread = ability.packets.iter().filter_map(|p| match p.delivery {
        Delivery::OverTime { seconds } => Some(seconds),
        _ => None,
    });
    // A little longer than the cast is still the same thing, told less exactly.
    let within = spread.filter(|seconds| *seconds <= 1.25 * cast_time);
    within.fold(0.0, f64::max).min(cast_time)
}

/// How much later than it comes out a use lands, for one that takes `seconds` to arrive. Coming out
/// little by little already puts its middle half a window later.
pub(crate) fn late(seconds: f64) -> f64 {
    if seconds > WINDOW {
        seconds - 0.5 * WINDOW
    } else {
        0.0
    }
}
