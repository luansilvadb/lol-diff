//! Damage beyond what a target had left moves on to the others being hit. Wasting it would make a
//! fight's length depend on where the steps fall.

use std::ops::Range;

use super::constants::MAX_UNITS;

/// `reached` may be below zero; `incoming` is what each one was hit with (0 for who is out of
/// reach by now) and `passed` what was already aimed past someone. Returns what found no one to
/// land on.
pub(crate) fn spill(
    team: Range<usize>,
    incoming: &[f64; MAX_UNITS],
    reached: &mut [f64; MAX_UNITS],
    passed: f64,
) -> f64 {
    let (mut over, mut base) = (passed, 0.0);
    for j in team.clone() {
        if reached[j] < 0.0 {
            over -= reached[j];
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
