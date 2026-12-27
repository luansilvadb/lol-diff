//! Who else is where someone stands: enemies around a fighter, and friends beside a target. Whoever
//! is out of the fight for the moment is in neither place, as it is in no area.

use super::board::Board;
use super::constants::MAX_UNITS;
use super::near::depths;
use super::roster::Roster;
use super::smooth::ramp;
use super::view::View;
use crate::model::geometry::beside;

/// How sure it is that no one of the team of `j` who still fights stands within `radius` of it.
pub(crate) fn alone(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    j: usize,
    radius: f64,
) -> f64 {
    let depths = depths(roster, board, views, j);
    let own = depths[roster.local(j)];
    let others = roster.team(roster.side(j)).zip(depths);
    let missing = others
        .filter(|&(other, _)| other != j)
        .map(|(other, depth)| {
            1.0 - views[other].helped * beside(radius, (depth - own).abs()) / roster.stretch
        });
    missing.product()
}

/// How sure it is that two enemies of `i` or more are within `radius` of it.
pub(crate) fn surrounded(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    i: usize,
    radius: f64,
) -> f64 {
    let (side, own) = (roster.side(i), roster.local(i));
    let (mut none, mut one) = (1.0, 0.0);
    for (k, j) in roster.foes(i).enumerate() {
        let apart = if side == 0 {
            board.distance[own][k]
        } else {
            board.distance[k][own]
        };
        let near = ramp(radius + 50.0 - apart, 0.0, 100.0) * views[j].weight.min(1.0);
        let there = near / roster.stretch;
        one = one * (1.0 - there) + none * there;
        none *= 1.0 - there;
    }
    (1.0 - none - one).max(0.0)
}
