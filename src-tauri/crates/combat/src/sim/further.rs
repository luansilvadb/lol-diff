//! Abilities that hit the same enemy more than once a use, for what counts the hits on each enemy.

use super::constants::MAX_SIDE;
use super::events::Events;
use crate::input::Counted;
use crate::model::offense::Offense;

/// Adds to the `counted` events that `landed` the hits past the first of each of them.
#[inline]
pub(crate) fn further(
    offense: &Offense,
    events: &Events,
    counted: Counted,
    landed: &mut [f64; MAX_SIDE],
) {
    for &(mask, more) in &offense.further {
        let those = Counted {
            attacks: false,
            abilities: mask & counted.abilities,
        };
        if those.abilities == 0 {
            continue;
        }
        for (landed, hits) in landed.iter_mut().zip(events.setting_off(those)) {
            *landed += hits * more;
        }
    }
}
