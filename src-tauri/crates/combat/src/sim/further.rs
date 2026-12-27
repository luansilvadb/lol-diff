//! Abilities that hit the same enemy more than once a use, for what counts the hits on each enemy.

use super::constants::{MAX_CASTS, MAX_SIDE};
use super::events::Events;
use crate::input::Counted;
use crate::model::offense::Offense;

/// Adds to the `counted` events that `landed` the hits past the first of each of them.
#[inline]
pub(crate) fn further(
    offense: &Offense,
    events: &Events,
    counted: Counted,
    times: &[(u8, f64)],
    landed: &mut [f64; MAX_SIDE],
) {
    for &(mask, more) in &offense.further {
        let abilities = mask & counted.abilities;
        for (ability, casts) in events.casts.iter().enumerate().take(MAX_CASTS) {
            if abilities & (1 << ability) == 0 {
                continue;
            }
            let weight = times
                .iter()
                .filter(|(key, _)| usize::from(*key) == ability)
                .map(|(_, weight)| weight - 1.0)
                .sum::<f64>()
                + 1.0;
            for (landed, hit) in landed.iter_mut().zip(casts) {
                *landed += hit * more * weight;
            }
        }
    }
}
