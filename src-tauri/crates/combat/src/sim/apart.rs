//! Who cannot be reached by some of the enemies while others can: whoever only those near can touch,
//! and two who fight each other out of everybody else's reach.

use super::aim::Aim;
use super::board::Board;
use super::constants::{MAX_SIDE, MAX_UNITS, REACH_BAND};
use super::roster::Roster;
use super::smooth::{covered, ramp, refreshed, Bounds};
use super::view::View;

/// `seconds` alone for a pair, `times` over.
pub(crate) fn part(
    roster: &Roster,
    board: &mut Board,
    (by, to): (usize, usize),
    (seconds, times): (f64, f64),
    dt: f64,
) {
    let (mine, theirs) = if by < to { (by, to) } else { (to, by) };
    let left = &mut board.apart[roster.local(mine)][roster.local(theirs)];
    *left = refreshed(*left, seconds, times, dt);
}

/// Lets a step go by. Whoever is left alone comes back at once.
pub(crate) fn pass(roster: &Roster, board: &mut Board, dt: f64) {
    if !roster.secludes {
        return;
    }
    let fell = |i: usize| board.state[i].health <= 0.0;
    for (a, i) in roster.team(0).enumerate() {
        for (b, j) in roster.team(1).enumerate() {
            let left = &mut board.apart[a][b];
            *left = if fell(i) || fell(j) {
                0.0
            } else {
                (*left - dt).at_least(0.0)
            };
        }
    }
}

/// How much each of the team of `i` can be helped by another of it: not at all, in the fights in
/// which either of them is alone with an enemy.
pub(crate) fn shut_off(roster: &Roster, board: &Board, i: usize, dt: f64) -> [f64; MAX_SIDE] {
    if !roster.secludes {
        return [1.0; MAX_SIDE];
    }
    let away = |j: usize| -> f64 {
        let held = roster.foes(j).map(|k| {
            let (mine, theirs) = if j < k { (j, k) } else { (k, j) };
            covered(board.apart[roster.local(mine)][roster.local(theirs)], dt)
        });
        held.sum::<f64>().at_most(1.0)
    };
    let own = away(i);
    let mut reached = [1.0; MAX_SIDE];
    for (reached, j) in reached.iter_mut().zip(roster.team(roster.side(i))) {
        if j != i {
            *reached = (1.0 - own) * (1.0 - away(j));
        }
    }
    reached
}

/// Takes the attention off whom each fighter cannot reach.
pub(crate) fn seclude(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    aims: &mut [Aim; MAX_UNITS],
    dt: f64,
) {
    if !roster.secludes {
        return;
    }
    let pairs = board.apart.map(|row| row.map(|left| covered(left, dt)));
    let together = |i: usize, j: usize| {
        let (mine, theirs) = if i < j { (i, j) } else { (j, i) };
        pairs[roster.local(mine)][roster.local(theirs)]
    };
    let away = |i: usize| -> f64 {
        let foes = roster.foes(i).map(|j| together(i, j));
        foes.sum::<f64>().at_most(1.0)
    };
    let away: [f64; MAX_UNITS] =
        std::array::from_fn(|i| if i < roster.units.len() { away(i) } else { 0.0 });
    let anyone = away.iter().any(|away| *away > 0.0);
    for (i, aim) in aims.iter_mut().enumerate().take(roster.units.len()) {
        shroud(roster, views, aim);
        if anyone {
            let with = |k: usize| together(i, aim.first + k) * views[aim.first + k].there;
            let with: [f64; MAX_SIDE] =
                std::array::from_fn(|k| if k < aim.count { with(k) } else { 0.0 });
            alone(aim, &with, away[i], &away);
        }
    }
}

/// Whoever stands outside of the shroud of an enemy cannot aim at it, and turns to the others.
fn shroud(roster: &Roster, views: &[View; MAX_UNITS], aim: &mut Aim) {
    let mut on = [1.0; MAX_SIDE];
    let mut any = false;
    for (k, on) in on.iter_mut().enumerate().take(aim.count) {
        let j = aim.first + k;
        let shrouded = views[j].shrouded;
        if shrouded > 0.0 {
            let past = aim.distance[k] - roster.units[j].shroud;
            *on = 1.0 - shrouded * ramp(past + 0.5 * REACH_BAND, 0.0, REACH_BAND);
            any = true;
        }
    }
    if !any {
        return;
    }
    let seen: [f64; MAX_SIDE] = std::array::from_fn(|k| aim.share[k] * on[k]);
    let whole: f64 = seen.iter().sum();
    let mut share = seen;
    for (k, seen_of) in seen.iter().enumerate().take(aim.count) {
        let (lost, others) = (aim.share[k] - seen_of, whole - seen_of);
        if lost <= 0.0 || others <= 0.0 {
            continue;
        }
        for (j, share) in share.iter_mut().enumerate().filter(|(j, _)| *j != k) {
            // Someone barely there draws hardly more for being the only one left.
            *share += lost * (seen[j] / others).at_most(4.0 * seen[j]);
        }
    }
    aim.share = share;
    aim.there = share.iter().sum::<f64>().at_most(1.0);
    aim.farthest = f64::INFINITY;
}

/// In the fights in which it is alone `with` an enemy it has nobody else to aim at; in the others it
/// turns from those who are `away` to who is left.
fn alone(aim: &mut Aim, with: &[f64; MAX_SIDE], own: f64, away: &[f64; MAX_UNITS]) {
    let whole: f64 = aim.share.iter().sum();
    let mut left = [0.0; MAX_SIDE];
    let mut drawn = 0.0;
    for (k, left) in left.iter_mut().enumerate().take(aim.count) {
        // Away with somebody else, that is.
        let there = 1.0 - (away[aim.first + k] - with[k]).at_least(0.0);
        *left = aim.share[k] * there;
        drawn += aim.present(k) * there;
    }
    let total: f64 = left.iter().sum();
    let scale = if total > 0.0 {
        (1.0 - own) * whole.at_most(drawn) / total
    } else {
        0.0
    };
    let mut there = 0.0;
    for (k, share) in aim.share.iter_mut().enumerate().take(aim.count) {
        *share = left[k] * scale + with[k];
        there += *share;
    }
    aim.there = there.at_most(1.0);
    aim.farthest = f64::INFINITY;
}
