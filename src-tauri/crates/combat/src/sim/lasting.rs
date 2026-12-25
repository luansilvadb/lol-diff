//! What the picture of a fighter needs worked out: how long it will last, and what the owners of
//! the same thing put on it together.

use super::board::Board;
use super::constants::{LAST_BREATH, MAX_UNITS};
use super::memory::Memory;
use super::roster::Roster;
use super::smooth::covered;
use crate::model::unit::Pool;

/// Share of the step someone about to fall is expected to act in, or falling a hair sooner or
/// later would give or take a whole step of its damage. Only while the fight would go on without
/// it: the end of the fight already cuts the step at the moment of the last death.
pub(crate) fn lasting(roster: &Roster, board: &Board, i: usize, dt: f64, allies: f64) -> f64 {
    let (state, memory) = (&board.state[i], &board.memory[i]);
    let unit = &roster.units[i];
    // Steadies the ratio when what is left and what is being lost are both next to nothing. Once
    // the loss is clear nothing is added: someone right at its line acts no more than past it.
    let losing = state.losing * dt;
    let breath = LAST_BREATH * unit.stats.health;
    let part = breath / (breath + losing);
    let slack = breath * part * part;
    // Whoever leaves to come back does it at its line, and the fight always goes on without it.
    let expected = |left: f64| ((left + slack) / (losing + slack)).min(1.0);
    let back = memory.revives.iter().fold(0.0, |most: f64, &r| most.max(r));
    let to_the_end = expected(state.health - state.shelter);
    let mut lasts = 1.0 - allies.max(back) * (1.0 - to_the_end);
    for (line, &ready) in unit.defense.stasis.iter().zip(&memory.stasis) {
        let left = state.health - line.below * (unit.stats.health + state.extra) * state.up;
        lasts += ready * (expected(left.max(0.0)) - lasts).min(0.0);
    }
    lasts
}

/// What the owners of one group put on someone together: the most any of them did, and the share
/// of the rest.
pub(crate) fn pooled(pool: &Pool, roster: &Roster, memory: &Memory, dt: f64) -> f64 {
    let mut by = [0.0; MAX_UNITS];
    for &(id, owner) in &pool.members {
        let (left, size) = memory.mods[id];
        by[owner] += size * covered(left, dt);
    }
    let all: f64 = by.iter().take(roster.units.len()).sum();
    let most = by.iter().fold(
        0.0,
        |most: f64, &one| if one.abs() > most.abs() { one } else { most },
    );
    most + pool.share * (all - most)
}
