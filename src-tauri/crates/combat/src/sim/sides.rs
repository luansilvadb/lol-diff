//! What each side of the fight has left, and where in a step it ran out.

use super::aim::Aim;
use super::board::Board;
use super::constants::{LAST_BREATH, MAX_UNITS};
use super::roster::Roster;
use super::smooth::ramp;
use super::state::State;
use super::view::View;
use crate::model::unit::Unit;

/// A team that fell did so part of the way through the step: everything stops at that moment.
/// Returns that part, for the step and for the health of each side, and puts `end` as it stood.
pub(crate) fn cut_at_death(
    roster: &Roster,
    before: &[f64; MAX_UNITS],
    end: &mut [f64; MAX_UNITS],
    (excess, revived): (&[f64; 2], &[bool; MAX_UNITS]),
) -> (f64, [f64; 2]) {
    let (alive, after) = (totals(roster, before), totals(roster, end));
    // The share of the step each team lasted.
    let lasted = [0, 1].map(|side| {
        if after[side] > 0.0 {
            1.0
        } else {
            alive[side] / (alive[side] + excess[side])
        }
    });
    let share = lasted[0].min(lasted[1]);
    // A fallen team's end is clamped to zero, so its own death is the measure of time.
    let parts = [0, 1].map(|side| (share / lasted[side]).min(1.0));
    if share < 1.0 {
        for (side, part) in parts.into_iter().enumerate() {
            // Healing stops with the fight as damage does; a revival is kept whole, being owed
            // either way.
            for i in roster.team(side) {
                if !revived[i] || end[i] < before[i] {
                    end[i] = before[i] + (end[i] - before[i]) * part;
                }
            }
        }
    }
    (share, parts)
}

/// In how many of the fights each side still has someone up. It is all of them until somebody fell
/// for want of a second life or a stasis that was not ready.
pub(crate) fn both_up(roster: &Roster, board: &Board) -> f64 {
    let side = |side: usize| {
        let states = || {
            roster
                .team(side)
                .map(|j| (&board.state[j], &roster.units[j]))
        };
        if states().all(|(state, _)| state.up >= 1.0) {
            return 1.0;
        }
        // Whoever has next to nothing left counts for that much less than the one with the most.
        let has = |(state, unit): (&State, &Unit)| {
            ramp(state.standing_share(unit.stats.health), 0.0, LAST_BREATH).max(1.0e-6)
        };
        let most = states().map(has).fold(0.0, f64::max);
        let gone = |one: (&State, &Unit)| (1.0 - one.0.up).powf(has(one) / most);
        1.0 - states().map(gone).product::<f64>()
    };
    side(0) * side(1)
}

/// Second lives still to use, by fighter.
pub(crate) fn lives(board: &Board) -> [f64; MAX_UNITS] {
    let mut lives = [0.0; MAX_UNITS];
    for (lives, memory) in lives.iter_mut().zip(&board.memory) {
        *lives = memory.revives.iter().sum();
    }
    lives
}

/// How much of each side some enemy can hurt right now.
pub(crate) fn under_fire(
    roster: &Roster,
    view: &[View; MAX_UNITS],
    aim: &[Aim; MAX_UNITS],
) -> [f64; 2] {
    [0, 1].map(|side| {
        roster
            .team(1 - side)
            .map(|i| aim[i].open(roster.units[i].reach + view[i].range))
            .fold(0.0, f64::max)
    })
}

pub(crate) fn health(roster: &Roster, board: &Board) -> [f64; MAX_UNITS] {
    let mut health = [0.0; MAX_UNITS];
    for (health, state) in health.iter_mut().zip(&board.state).take(roster.units.len()) {
        *health = state.health;
    }
    health
}

pub(crate) fn totals(roster: &Roster, health: &[f64; MAX_UNITS]) -> [f64; 2] {
    [0, 1].map(|side| roster.team(side).map(|i| health[i]).sum())
}
