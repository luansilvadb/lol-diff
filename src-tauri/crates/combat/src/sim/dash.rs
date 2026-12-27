//! Dashes and blinks, which move a pair at once.

use super::board::Board;
use super::constants::{LEASH, MAX_SIDE, MAX_UNITS};
use super::roster::Roster;
use super::smooth::Bounds;
use super::view::View;

/// Dashes close on the target without going past where the one dashing wants to stand. In each
/// pair the longer stance moves first, so neither side is favored by the order of the lists.
pub(crate) fn dashes(
    roster: &Roster,
    board: &mut Board,
    views: &[View; MAX_UNITS],
    lengths: &[[f64; MAX_SIDE]; MAX_UNITS],
) {
    let stance = |i: usize| roster.units[i].stance + views[i].range;
    for (a, i) in roster.team(0).enumerate() {
        for (b, j) in roster.team(1).enumerate() {
            if lengths[i][b] == 0.0 && lengths[j][a] == 0.0 {
                continue;
            }
            let mut both = [(stance(i), lengths[i][b]), (stance(j), lengths[j][a])];
            if both[0].0 < both[1].0 {
                both.swap(0, 1);
            }
            let distance = &mut board.distance[a][b];
            for (stance, length) in both {
                // A negative length is a blink away, as far as there is room to go.
                if length < 0.0 {
                    *distance = (*distance - length).at_most(distance.at_least(2.0 * LEASH));
                } else if *distance > stance {
                    *distance = (*distance - length).at_least(stance);
                }
            }
        }
    }
}
