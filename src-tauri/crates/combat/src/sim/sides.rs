//! What each side of the fight has left, and where in a step it ran out.

use super::aim::Aim;
use super::board::Board;
use super::constants::MAX_UNITS;
use super::roster::Roster;
use super::view::View;

/// A team that fell did so part of the way through the step: everything stops at that moment.
/// Returns that part, for the step and for the health of each side, and puts `end` as it stood.
/// It took a side `took` to fall, and `excess` came after that.
pub(crate) fn cut_at_death(
    roster: &Roster,
    before: &[f64; MAX_UNITS],
    end: &mut [f64; MAX_UNITS],
    (took, excess, revived): (&[f64; 2], &[f64; 2], &[bool; MAX_UNITS]),
    haunted: [bool; 2],
) -> (f64, [f64; 2]) {
    let after = totals(roster, end);
    // The share of the step each team lasted.
    let lasted = [0, 1].map(|side| {
        if after[side] > 0.0 || haunted[side] {
            1.0
        } else {
            took[side] / (took[side] + excess[side])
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
