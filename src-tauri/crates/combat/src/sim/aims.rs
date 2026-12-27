//! How the attention of each fighter is split over the enemies in a step.

use super::aim::Aim;
use super::board::Board;
use super::constants::{MAX_SIDE, MAX_UNITS, REACH_BAND};
use super::roster::Roster;
use super::smooth::Bounds;
use super::view::View;

/// How much sooner than its share of the attention what someone draws in all starts to fade.
const HAIR: f64 = 4.0;
/// The least that counts as walking, in units.
const STILL: f64 = 1.0e-3;

/// `pulls` is how attractive each enemy is to each fighter. Every step writes over all there is of
/// the enemies there are.
pub(crate) fn aims(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    pulls: &[[f64; MAX_SIDE]; MAX_UNITS],
    aims: &mut [Aim; MAX_UNITS],
) {
    let ranged = roster.tuning.back_focus;
    let there = [1, 0].map(|side| there(roster, board, views, side));
    let foes = [1, 0].map(|side| {
        let up = roster.team(side).filter(|&j| board.state[j].health > 0.0);
        up.map(|j| views[j].caught).sum()
    });
    let whole = [1, 0].map(|side| roster.team(side).all(|j| views[j].caught >= 1.0));
    for (i, unit) in roster.units.iter().enumerate() {
        let (side, team) = (roster.side(i), roster.foes(i));
        let aim = &mut aims[i];
        (aim.foes, aim.whole) = (foes[side], whole[side]);
        aim.first = team.start;
        aim.count = team.len();
        // Who fights at arm's length hits whoever it gets to.
        let back = ranged + unit.front * (1.0 - ranged);
        let local = roster.local(i);
        let mut total = 0.0;
        for (k, j) in team.enumerate() {
            aim.caught[k] = views[j].caught;
            let (a, b) = if side == 0 { (local, k) } else { (k, local) };
            // Of someone who stands still, a hair: the average over no way at all has no value.
            let (distance, drift) = (board.distance[a][b], board.drift[a][b].at_least(STILL));
            aim.distance[k] = distance;
            aim.near[k] = distance - drift - REACH_BAND;
            aim.far[k] = distance + drift;
            aim.walked[k] = 2.0 * drift;
            let front = roster.units[j].front;
            aim.share[k] = (back + (1.0 - back) * front) * views[j].weight * pulls[i][k];
            total += aim.share[k];
        }
        if !aim.whole {
            let mut faint = [0.0; MAX_SIDE];
            for (faint, j) in faint.iter_mut().zip(roster.foes(i)) {
                *faint = drawn(&views[j]) / views[j].there.at_least(f64::MIN_POSITIVE);
            }
            total = aim.part_time(&faint);
        }
        aim.there = there[side];
        // Nobody to target leaves nothing in reach, whatever the range.
        aim.farthest = f64::INFINITY;
        if total > 0.0 {
            let scale = aim.there / total;
            aim.share.iter_mut().for_each(|share| *share *= scale);
            aim.farthest = (0..aim.count)
                .filter(|&k| aim.share[k] > 0.0)
                .map(|k| aim.far[k])
                .fold(0.0, f64::max);
        }
    }
}

/// How much of anyone there is to aim at on the team of `gone` once it is out of reach.
pub(crate) fn others(roster: &Roster, views: &[View; MAX_UNITS], gone: usize) -> f64 {
    let team = roster.team(roster.side(gone));
    let drawn = team.filter(|&k| k != gone).map(|k| drawn(&views[k]));
    drawn.sum::<f64>().at_most(1.0)
}

/// The attention of `aim` once enemy `gone` is out of reach: on the `others`.
pub(crate) fn without(aim: &Aim, gone: usize, others: f64) -> Aim {
    let mut left = *aim;
    left.share[gone] = 0.0;
    left.there = others;
    let had: f64 = left.share.iter().sum();
    if had > 0.0 {
        let more = others / had;
        left.share.iter_mut().for_each(|share| *share *= more);
    }
    left
}

/// How much of anyone there is to aim at on a side.
fn there(roster: &Roster, board: &Board, views: &[View; MAX_UNITS], side: usize) -> f64 {
    let up = |j: &usize| board.state[*j].health > 0.0;
    let up = || roster.team(side).filter(up).map(|j| &views[j]);
    // For how long none of those who will be back is out of the fight.
    let all = up().map(|view| view.there).fold(f64::INFINITY, f64::min);
    if all >= 1.0 {
        return if all.is_finite() { 1.0 } else { 0.0 };
    }
    // Someone at a thread does not take everything there is while the others are away: a hair more
    // health would cost its team as much as a whole bar.
    let meanwhile = up().map(|view| {
        let rest = 1.0 - all / view.there.at_least(f64::MIN_POSITIVE);
        drawn(view) * rest.at_least(0.0)
    });
    all + meanwhile.sum::<f64>().at_most(1.0 - all)
}

/// The most that someone draws of the attention the others leave.
fn drawn(view: &View) -> f64 {
    (HAIR * view.helped).at_most(view.there)
}
