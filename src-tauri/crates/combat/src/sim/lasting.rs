//! What the picture of a fighter needs worked out: how long it will last, and what the owners of
//! the same thing put on it together.

use super::board::Board;
use super::constants::MAX_UNITS;
use super::roster::Roster;
use super::smooth::covered;
use crate::model::unit::Pool;

/// Share of its health a second that someone is taken to lose at the least, when how long it has to
/// its line depends on it.
const HAIR: f64 = 0.02;

/// Share of the step someone about to leave for a while is expected to act in, before and after
/// that, or crossing its line a hair sooner or later would give or take a whole step of its damage.
/// Who falls for good does not leave: its output already fades with its health.
pub(crate) fn lasting(roster: &Roster, board: &Board, i: usize, dt: f64) -> f64 {
    let (state, memory) = (&board.state[i], &board.memory[i]);
    let unit = &roster.units[i];
    let losing = state.losing.max(HAIR * unit.stats.health);
    let mut lasts: f64 = 1.0;
    let mut leaves = |ready: f64, line: f64, seconds: f64| {
        let until = (state.health - line).max(0.0) / losing;
        lasts = lasts.min(1.0 - ready * (dt - until).clamp(0.0, seconds) / dt);
    };
    for (&ready, life) in memory.revives.iter().zip(&unit.defense.revives) {
        leaves(ready, state.shelter, life.delay);
    }
    let max = (unit.stats.health + state.extra) * state.up;
    for (&ready, line) in memory.stasis.iter().zip(&unit.defense.stasis) {
        leaves(ready, line.below * max, line.seconds);
    }
    lasts
}

/// What the owners of one group put on someone together: the most any of them did, and the share
/// of the rest.
pub(crate) fn pooled(pool: &Pool, roster: &Roster, mods: &[(f64, f64)], dt: f64) -> f64 {
    let mut by = [0.0; MAX_UNITS];
    for &(id, owner) in &pool.members {
        let (left, size) = mods[id];
        by[owner] += size * covered(left, dt);
    }
    let all: f64 = by.iter().take(roster.units.len()).sum();
    let most = by.iter().fold(
        0.0,
        |most: f64, &one| if one.abs() > most.abs() { one } else { most },
    );
    most + pool.share * (all - most)
}
