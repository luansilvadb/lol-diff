//! Damage beyond what a target had left moves on to the others being hit. Wasting it would make a
//! fight's length depend on where the steps fall.

use std::ops::Range;

use super::constants::MAX_UNITS;

/// What may move on to someone else.
pub(crate) struct Over<'a> {
    /// What each one was hit with, 0 for who is out of reach by now.
    pub incoming: &'a [f64; MAX_UNITS],
    /// The share of it that someone else can still be hit with.
    pub loose: &'a [f64; MAX_UNITS],
    /// What was already aimed past someone.
    pub passed: f64,
}

/// `reached` may be below zero; what cannot move on from there is added to `wasted`. Returns what
/// found no one to land on.
pub(crate) fn spill(
    team: Range<usize>,
    what: Over,
    reached: &mut [f64; MAX_UNITS],
    wasted: &mut [f64; MAX_UNITS],
) -> f64 {
    let incoming = what.incoming;
    let (mut over, mut base) = (what.passed, 0.0);
    for j in team.clone() {
        if reached[j] < 0.0 {
            over -= reached[j] * what.loose[j];
            wasted[j] -= reached[j] * (1.0 - what.loose[j]);
            reached[j] = 0.0;
        } else {
            base += incoming[j].min(reached[j]);
        }
    }
    if over <= 0.0 {
        return 0.0;
    }
    let mut placed = 0.0;
    if base > 0.0 {
        for j in team {
            let room = reached[j];
            // The 0.25 keeps a barely scratched bystander from receiving everything at once.
            let extra = (over * incoming[j].min(room) / (base + 0.25 * over)).min(room);
            reached[j] -= extra;
            placed += extra;
        }
    }
    (over - placed).max(0.0)
}
