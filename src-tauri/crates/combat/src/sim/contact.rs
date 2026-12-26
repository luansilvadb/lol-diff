//! When the fight began for each fighter: with the first blow it gave or took. What the game counts
//! from entering combat counts from there, not from when the teams saw each other.

use super::board::Board;
use super::constants::MAX_UNITS;
use super::roster::Roster;
use super::smooth::ramp;
use super::tally::Tally;

/// Share of a fighter's health that is a blow of a fight for sure.
const BLOW: f64 = 0.005;

/// Notes the blows of a step of `dt` seconds. Returns how surely each fighter is in it by now.
pub(crate) fn engage(
    roster: &Roster,
    board: &mut Board,
    tally: &Tally,
    dt: f64,
) -> [f64; MAX_UNITS] {
    let mut begun = [0.0; MAX_UNITS];
    for (i, unit) in roster.units.iter().enumerate() {
        let state = &mut board.state[i];
        let blows = tally.dealt[i] + tally.taken[i];
        let now = (state.begun + ramp(blows, 0.0, BLOW * unit.stats.health)).min(1.0);
        // The first of them came at any moment of the step.
        state.engaged += dt * 0.5 * (state.begun + now);
        state.begun = now;
        begun[i] = state.begun;
    }
    begun
}
