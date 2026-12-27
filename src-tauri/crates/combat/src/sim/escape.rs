//! Whoever is losing wants out, and gets out as far as nothing holds it: control, slows, legs and
//! dashes of both sides.
//!
//! The simulation is one average fight, and in an even one either side may turn out to be losing.
//! So each side has a chance of being the one behind, which moves smoothly with what both have
//! lost, and what a side loses later counts by whether the loser of that fight was still there.

use super::aim::Aim;
use super::board::Board;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::roster::Roster;
use super::smooth::Bounds;
use super::view::View;

/// Bars lost, by fighter, that make a side that is losing want to leave.
const ENOUGH: f64 = 0.5;
/// How far real fights stray from the average one, as a share of what was lost so far.
const LUCK: f64 = 0.25;
/// What the winner of a decided fight loses for each bar of the loser.
const WINNER: f64 = 0.4;
/// Seconds a getaway takes, over which a dash counts as so much more speed.
const GETAWAY: f64 = 3.0;
/// Units per second of advantage that take the odds of getting away from even to 3 in 4.
const CLEAR: f64 = 80.0;

#[derive(Default)]
pub(crate) struct Leaving {
    /// For each side, how long it could have been getting away for, were it the one losing.
    spent: [f64; 2],
    /// What each side had lost as the last step began, and how long that was.
    before: ([f64; 2], f64),
}

impl Leaving {
    /// Lets `seconds` of contact pass in a step of `dt` that began with the bars each side has
    /// `lost`. Returns how much what each side loses now still counts.
    pub fn pass(
        &mut self,
        roster: &Roster,
        board: &Board,
        (views, aims): (&[View; MAX_UNITS], &[Aim; MAX_UNITS]),
        lost: [f64; 2],
        (dt, seconds): (f64, f64),
    ) -> [f64; 2] {
        let size = roster.team(0).len().max(roster.team(1).len()) as f64;
        // Halfway through the step, at the pace of the one before.
        let (before, whole) = std::mem::replace(&mut self.before, (lost, dt));
        let ahead = if whole > 0.0 { 0.5 * dt / whole } else { 0.0 };
        let halfway = |side: usize| lost[side] + ahead * (lost[side] - before[side]);
        let [mine, theirs] = [0, 1].map(|side| halfway(side).at_least(0.0) / size);
        let luck = LUCK * (mine * mine + theirs * theirs).sqrt() + 0.01;
        let still = [0, 1].map(|side| {
            let free = freedom(roster, board, views, aims, side);
            let before = self.spent[side];
            // By what it lost itself. Counting off what the others did had whoever hurt them more
            // stay for longer in a fight lost all the same, and be worse off for it.
            let wants = likely(([mine, theirs][side] - ENOUGH) / luck);
            self.spent[side] += roster.tuning.escape * wants * free * seconds;
            (-0.5 * (before + self.spent[side])).exp()
        });
        [0, 1].map(|side| {
            // Either this side is the loser, or it is the winner and loses less.
            let behind = if side == 0 {
                mine - theirs
            } else {
                theirs - mine
            };
            let loser = likely(behind / luck);
            let winner = WINNER * (1.0 - loser);
            (loser * still[side] + winner * still[1 - side]) / (loser + winner)
        })
    }
}

/// From no chance to certainty, even at zero: about 1 in 4 at -1.
#[inline]
fn likely(by: f64) -> f64 {
    0.5 + 0.5 * by / (3.0 + by * by).sqrt()
}

/// The odds of a side getting away from whoever is after it, by fighter still up.
fn freedom(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    aims: &[Aim; MAX_UNITS],
    side: usize,
) -> f64 {
    let mut chasing = [0.0; MAX_SIDE];
    for (pace, j) in chasing.iter_mut().zip(roster.team(1 - side)) {
        *pace = legs(roster, board, views, j, false);
    }
    let (mut free, mut up, mut there) = (0.0, 0.0, 0.0);
    for (k, i) in roster.team(side).enumerate() {
        let (mut pace, mut after) = (0.0, 0.0);
        for (chaser, j) in chasing.iter().zip(roster.team(1 - side)) {
            pace += chaser * aims[j].share[k];
            after += aims[j].share[k];
        }
        // Whoever is there for part of the step is as quick as ever in it, and meanwhile the others
        // do not wait.
        let part = views[i].caught * views[i].lasts;
        if after <= 0.0 || part <= 0.0 {
            continue;
        }
        let lead = legs(roster, board, views, i, true) / part - pace / after;
        // Whoever is about to fall draws less attention and has less left to save.
        let weight = views[i].weight * views[i].lasts;
        free += weight * likely(lead / CLEAR);
        up += weight;
        there += part;
    }
    if up > 0.0 {
        free / up * there.at_most(1.0)
    } else {
        0.0
    }
}

/// Units per second over a getaway: walking as held and slowed right now, and dashes at hand.
fn legs(roster: &Roster, board: &Board, views: &[View; MAX_UNITS], i: usize, leaving: bool) -> f64 {
    if roster.units[i].leaps == 0 {
        return views[i].speed;
    }
    let mut leaps = 0.0;
    for (cast, memory) in roster.units[i].casts.iter().zip(&board.memory[i].casts) {
        let length = match (leaving, cast.to_foe) {
            (false, _) => cast.dash,
            (true, false) => cast.dash + cast.retreat,
            (true, true) => cast.retreat,
        };
        if length > 0.0 && cast.trigger.is_none() {
            leaps += length * (memory.refill.at_hand().clamp(0.0, 1.0) / GETAWAY + cast.recharge);
        }
    }
    views[i].speed + leaps * views[i].unheld
}
