//! Sleep: whoever is under it does nothing, and the first damage wakes it.

use super::inbox::Inbox;
use super::state::State;
use crate::input::ControlKind;

/// Share of the sleeper's health that is a blow for sure: about one basic attack. Damage comes evenly
/// over a step here, and a first drop of it cannot wake anyone in every one of the fights.
const BLOW: f64 = 0.04;

/// Wakes who was asleep as the step began by the damage of the step. What put it to sleep during the
/// step is not in it yet, so nobody is woken by the very thing that made it sleep.
#[inline]
pub(crate) fn wake(state: &mut State, inbox: &Inbox, health: f64) {
    let left = &mut state.holds.left[ControlKind::Sleep as usize];
    if *left > 0.0 {
        let damage: f64 = inbox.damage.iter().sum();
        *left *= (-damage / (BLOW * health)).exp();
    }
}
