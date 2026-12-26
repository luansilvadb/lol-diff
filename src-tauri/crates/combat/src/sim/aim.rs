//! Who each fighter is hitting. There is no chosen target: the output is split over the enemies by
//! who stands in front, who can still be targeted and who is worth hitting (`focus`).

use super::board::Board;
use super::constants::{MAX_SIDE, MAX_UNITS, REACH_BAND, REGROUP};
use super::roster::Roster;
use super::smooth::{ramp, Bounds};
use super::view::View;

/// How much sooner than its share of the attention what someone draws in all starts to fade.
const HAIR: f64 = 4.0;

/// One attacker's enemies. Indices are local to the enemy team.
#[derive(Clone, Copy, Default)]
pub(crate) struct Aim {
    pub first: usize,
    pub count: usize,
    /// Share of the attention. Adds up to 1, or to less while whoever is left is barely there (a
    /// stasis ending mid-step): the shares say how much is aimed, not only at whom, or an enemy
    /// with any attention at all would draw all of it.
    pub share: [f64; MAX_SIDE],
    pub distance: [f64; MAX_SIDE],
    /// `View::caught` of each of them.
    pub caught: [f64; MAX_SIDE],
    /// How much of anyone there is to aim at, 0..=1: what the shares add up to.
    there: f64,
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

    /// Whether anyone worth hitting is within `range`: 1 for yes, less as the last one leaves
    /// or stops being targetable. Barely targetable enemies count for little.
    #[inline]
    pub fn open(&self, range: f64) -> f64 {
        if range >= self.farthest {
            return self.there;
        }
        let worth = |k: usize| self.reach(k, range) * (4.0 * self.share[k]).at_most(1.0);
        (0..self.count).map(worth).sum::<f64>().at_most(self.there)
    }

    /// The same for something that only goes to some: `on[k]` is how much enemy `k` is one of them.
    pub fn only(&self, on: [f64; MAX_SIDE]) -> Aim {
        let mut some = *self;
        let mut there = 0.0;
        for (share, on) in some.share.iter_mut().zip(on).take(self.count) {
            *share *= on;
            there += (4.0 * *share).at_most(1.0);
        }
        some.there = self.there.at_most(there);
        // Whoever is not one of them is out of reach, however near.
        some.farthest = f64::INFINITY;
        some
    }

    /// Someone there for half of a step draws half of what it would all along, and meanwhile the
    /// others share the rest. As a weight half as large among theirs it would draw far more than
    /// half, the more so the more it draws. Returns what the attention adds up to.
    fn part_time(&mut self) -> f64 {
        let part = self.share;
        let present: f64 = part.iter().sum();
        for (k, &own) in part.iter().enumerate() {
            let others = present - own;
            if own <= 0.0 || others <= 0.0 {
                continue;
            }
            let away = own / self.caught[k].at_least(f64::MIN_POSITIVE) - own;
            for (j, share) in self.share.iter_mut().enumerate() {
                if j != k {
                    *share += away * (part[j] / others).at_most(1.0);
                }
            }
        }
        self.share.iter().sum()
    }

    /// Where a steady stream of hits lands: on whoever is within reach, by attention. Of the
    /// attention on someone out of reach only `REGROUP` goes to the others: reaching everyone is
    /// worth something, or having more to choose from would only spread the damage thinner.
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
            let scale = 1.0 + REGROUP * (self.open(range) / total - 1.0);
            hits.iter_mut().for_each(|hit| *hit *= scale);
        }
        hits
    }
}

/// `pulls` is how attractive each enemy is to each fighter.
pub(crate) fn aims(
    roster: &Roster,
    board: &Board,
    views: &[View; MAX_UNITS],
    pulls: &[[f64; MAX_SIDE]; MAX_UNITS],
    aims: &mut [Aim; MAX_UNITS],
) {
    let ranged = roster.tuning.back_focus;
    let there = [0, 1].map(|side| there(roster, board, views, side));
    for (i, unit) in roster.units.iter().enumerate() {
        let team = roster.foes(i);
        aims[i] = Aim::default();
        let aim = &mut aims[i];
        aim.first = team.start;
        aim.count = team.len();
        // Who fights at arm's length hits whoever it gets to.
        let back = ranged + unit.front * (1.0 - ranged);
        let local = roster.local(i);
        let mut total = 0.0;
        for (k, j) in team.enumerate() {
            aim.caught[k] = views[j].caught;
            aim.distance[k] = if roster.side(i) == 0 {
                board.distance[local][k]
            } else {
                board.distance[k][local]
            };
            let front = roster.units[j].front;
            aim.share[k] = (back + (1.0 - back) * front) * views[j].weight * pulls[i][k];
            total += aim.share[k];
        }
        if aim.caught[..aim.count]
            .iter()
            .any(|&caught| 0.0 < caught && caught < 1.0)
        {
            total = aim.part_time();
        }
        aim.there = there[1 - roster.side(i)];
        // Nobody to target leaves nothing in reach, whatever the range.
        aim.farthest = f64::INFINITY;
        if total > 0.0 {
            let scale = aim.there / total;
            aim.share.iter_mut().for_each(|share| *share *= scale);
            aim.farthest = (0..aim.count)
                .filter(|&k| aim.share[k] > 0.0)
                .map(|k| aim.distance[k])
                .fold(0.0, f64::max);
        }
    }
}

/// How much of anyone there is to aim at on a side.
fn there(roster: &Roster, board: &Board, views: &[View; MAX_UNITS], side: usize) -> f64 {
    let team = roster.team(side);
    // Out of the fight, and about to be back in it.
    let back_soon = team.clone().filter(|&j| board.state[j].health > 0.0);
    let away = back_soon.map(|j| 1.0 - views[j].there).fold(0.0, f64::max);
    // Someone at a thread does not take everything there is while the others are away: a hair more
    // health would cost its team as much as a whole bar.
    let each = team.map(|j| {
        let (up, faint) = (
            views[j].there,
            (HAIR * views[j].helped).at_most(views[j].there),
        );
        up + (faint - up) * away
    });
    each.sum::<f64>().at_most(1.0)
}
