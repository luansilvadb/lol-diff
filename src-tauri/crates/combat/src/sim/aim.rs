//! Who each fighter is hitting. There is no chosen target: the output is split over the enemies by
//! a priority that depends only on who stands in front, and on who can still be targeted.

use super::board::Board;
use super::constants::{BACK_FOCUS_MELEE, BACK_FOCUS_RANGED, MAX_SIDE, MAX_UNITS, REACH_BAND};
use super::roster::Roster;
use super::smooth::ramp;
use super::view::View;

/// One attacker's enemies. Indices are local to the enemy team.
#[derive(Clone, Copy, Default)]
pub(crate) struct Aim {
    pub first: usize,
    pub count: usize,
    /// Share of the attention. Adds up to 1, or to 0 when nobody can be targeted.
    pub share: [f64; MAX_SIDE],
    pub distance: [f64; MAX_SIDE],
    /// Distance to the farthest enemy that draws any attention: from this range on, everyone is in
    /// reach and the shares are the answer.
    farthest: f64,
}

impl Aim {
    /// How much of an action with this range can land on enemy `k`.
    #[inline]
    pub fn reach(&self, k: usize, range: f64) -> f64 {
        ramp(range + REACH_BAND - self.distance[k], 0.0, REACH_BAND)
    }

    /// Whether anyone worth hitting is within `range`: 1 for yes, less as the last one leaves.
    /// Barely targetable enemies count for little.
    #[inline]
    pub fn open(&self, range: f64) -> f64 {
        if range >= self.farthest {
            return 1.0;
        }
        let worth = |k: usize| self.reach(k, range) * (4.0 * self.share[k]).min(1.0);
        (0..self.count).map(worth).sum::<f64>().min(1.0)
    }

    /// Where a steady stream of hits lands: whoever is within reach takes it, by attention, so
    /// nothing is wasted on an enemy who is not there. Adds up to `open`.
    #[inline]
    pub fn spread(&self, range: f64) -> [f64; MAX_SIDE] {
        if range >= self.farthest {
            return self.share;
        }
        let mut hits = [0.0; MAX_SIDE];
        let mut total = 0.0;
        for (k, hit) in hits.iter_mut().enumerate().take(self.count) {
            *hit = self.share[k] * self.reach(k, range);
            total += *hit;
        }
        if total > 0.0 {
            let scale = self.open(range) / total;
            hits.iter_mut().for_each(|hit| *hit *= scale);
        }
        hits
    }
}

pub(crate) fn aims(roster: &Roster, board: &Board, views: &[View; MAX_UNITS]) -> [Aim; MAX_UNITS] {
    let mut aims = [Aim::default(); MAX_UNITS];
    for (i, unit) in roster.units.iter().enumerate() {
        let team = roster.foes(i);
        let aim = &mut aims[i];
        aim.first = team.start;
        aim.count = team.len();
        let back = BACK_FOCUS_RANGED + unit.front * (BACK_FOCUS_MELEE - BACK_FOCUS_RANGED);
        let local = roster.local(i);
        let mut total = 0.0;
        for (k, j) in team.enumerate() {
            aim.distance[k] = if roster.side(i) == 0 {
                board.distance[local][k]
            } else {
                board.distance[k][local]
            };
            let front = roster.units[j].front;
            aim.share[k] = (back + (1.0 - back) * front) * views[j].weight;
            total += aim.share[k];
        }
        // Nobody to target leaves nothing in reach, whatever the range.
        aim.farthest = f64::INFINITY;
        if total > 0.0 {
            aim.share.iter_mut().for_each(|share| *share /= total);
            aim.farthest = (0..aim.count)
                .filter(|&k| aim.share[k] > 0.0)
                .map(|k| aim.distance[k])
                .fold(0.0, f64::max);
        }
    }
    aims
}
