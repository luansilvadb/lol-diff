//! Who each fighter is hitting. There is no chosen target: the output is split over the enemies by
//! who stands in front, who can still be targeted and who is worth hitting (`focus`).

use super::constants::{MAX_SIDE, REACH_BAND, REGROUP};
use super::smooth::Bounds;

/// One attacker's enemies. Indices are local to the enemy team.
#[derive(Clone, Copy, Default)]
pub(crate) struct Aim {
    pub first: usize,
    pub count: usize,
    /// Share of the attention. Adds up to 1, or to less while whoever is left is barely there (a
    /// stasis ending mid-step): the shares say how much is aimed, not only at whom, or an enemy
    /// with any attention at all would draw all of it.
    pub share: [f64; MAX_SIDE],
    /// In the middle of the step.
    pub distance: [f64; MAX_SIDE],
    /// The range that begins to reach each of them, the one that reaches it all along, and how far
    /// it walks during the step.
    pub(super) near: [f64; MAX_SIDE],
    pub(super) far: [f64; MAX_SIDE],
    pub(super) walked: [f64; MAX_SIDE],
    /// `View::caught` of each of them, that of all those still up together, and whether each can be
    /// hit all along.
    pub caught: [f64; MAX_SIDE],
    pub foes: f64,
    pub whole: bool,
    /// How much of anyone there is to aim at, 0..=1: what the shares add up to.
    pub(super) there: f64,
    /// Distance to the farthest enemy that draws any attention: from this range on, everyone is in
    /// reach all along and the shares are the answer.
    pub(super) farthest: f64,
}

impl Aim {
    /// How much of an action with this range can land on enemy `k`: on average over the step, or
    /// someone who walks in halfway through would be in reach all along, or never.
    #[inline]
    pub fn reach(&self, k: usize, range: f64) -> f64 {
        if range >= self.far[k] {
            return 1.0;
        }
        let past = range - self.near[k];
        if past <= 0.0 {
            return 0.0;
        }
        let sum = |to: f64| {
            let inside = to.at_least(0.0).at_most(REACH_BAND);
            (0.5 / REACH_BAND) * inside * inside + (to - REACH_BAND).at_least(0.0)
        };
        (sum(past) - sum(past - self.walked[k])) / self.walked[k]
    }

    /// `reach` of each of them.
    #[inline]
    pub fn reaches(&self, range: f64) -> [f64; MAX_SIDE] {
        let mut reaches = [1.0; MAX_SIDE];
        for (k, reach) in reaches.iter_mut().enumerate().take(self.count) {
            *reach = self.reach(k, range);
        }
        reaches
    }

    /// The attention on those within `range`.
    #[inline]
    pub fn within(&self, range: f64) -> [f64; MAX_SIDE] {
        let mut within = self.share;
        if range < self.farthest {
            for (k, share) in within.iter_mut().enumerate().take(self.count) {
                *share *= self.reach(k, range);
            }
        }
        within
    }

    /// Whether anyone worth hitting is within `range`: 1 for yes, less as the last one leaves
    /// or stops being targetable. Barely targetable enemies count for little.
    #[inline]
    pub fn open(&self, range: f64) -> f64 {
        if range >= self.farthest {
            return self.there;
        }
        let mut open = 0.0;
        for k in 0..self.count {
            open += self.reach(k, range) * self.present(k);
        }
        open.at_most(self.there)
    }

    /// Whether enemy `k` can be targeted, more or less.
    #[inline]
    pub fn present(&self, k: usize) -> f64 {
        (4.0 * self.share[k]).at_most(1.0)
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
    /// others share the rest, each up to its part of `most`. As a weight half as large among theirs
    /// it would draw far more than half, the more so the more it draws. Returns what the attention
    /// adds up to.
    pub(super) fn part_time(&mut self, most: &[f64; MAX_SIDE]) -> f64 {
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
                    *share += away * (part[j] / others).at_most(most[j]);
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
        self.among(range, &self.reaches(range))
    }

    /// `spread` with the `reaches` of that range at hand.
    #[inline]
    pub fn among(&self, range: f64, reach: &[f64; MAX_SIDE]) -> [f64; MAX_SIDE] {
        if range >= self.farthest {
            return self.share;
        }
        let mut hits = [0.0; MAX_SIDE];
        let (mut total, mut open) = (0.0, 0.0);
        for (k, hit) in hits.iter_mut().enumerate().take(self.count) {
            *hit = self.share[k] * reach[k];
            total += *hit;
            open += reach[k] * self.present(k);
        }
        if total > 0.0 {
            let scale = 1.0 + REGROUP * (open.at_most(self.there) / total - 1.0);
            hits.iter_mut().for_each(|hit| *hit *= scale);
        }
        hits
    }
}
