//! The cooldowns one slot keeps, one for each enemy. Nobody changes targets with every blow: what a
//! use splits among several is the chance that each is the one being hit. So none has had more of it
//! than the most surely a use got to it, and all of those still there to be hit no more, together,
//! than what one use gets to. When one falls, what it had no longer counts, and whoever is turned to
//! gets its own.

use super::constants::MAX_SIDE;
use super::refill::Refill;

#[derive(Clone, Debug)]
pub(crate) struct Each {
    /// Each counted only over the fights in which that enemy has been got to.
    refill: [Refill; MAX_SIDE],
    /// In how many that is: the most surely one use has got to it.
    reached: [f64; MAX_SIDE],
    stored: f64,
}

impl Each {
    pub fn new(ready: f64, stored: f64) -> Self {
        Self {
            refill: std::array::from_fn(|_| Refill::new(ready, stored, 0.0)),
            reached: [0.0; MAX_SIDE],
            stored,
        }
    }

    pub fn pass(&mut self, share: f64) {
        self.refill.iter_mut().for_each(|refill| refill.pass(share));
    }

    /// Spends what goes out of the uses `wanted` on each enemy, when one use gets to them as `cover`
    /// says, and returns which share of them that is, at most `paid_for`.
    pub fn take(
        &mut self,
        wanted: &[f64; MAX_SIDE],
        cover: &[f64; MAX_SIDE],
        paid_for: f64,
    ) -> [f64; MAX_SIDE] {
        let (mut granted, together) = self.room(cover);
        for (granted, wanted) in granted.iter_mut().zip(wanted) {
            *granted = granted.min(*wanted);
        }
        let all: f64 = granted.iter().sum();
        let fits = if all > together { together / all } else { 1.0 };
        let mut share = [0.0; MAX_SIDE];
        for (k, share) in share.iter_mut().enumerate() {
            if granted[k] > 0.0 {
                *share = (granted[k] * fits / wanted[k]).min(paid_for);
                self.refill[k].spend(wanted[k] * *share / self.reached[k]);
            }
        }
        share
    }

    /// Uses there are for each of those in `cover`, and for all of them together.
    fn room(&mut self, cover: &[f64; MAX_SIDE]) -> ([f64; MAX_SIDE], f64) {
        let mut room = [0.0; MAX_SIDE];
        let (mut had, mut turns) = (0.0, 0.0);
        for (k, &cover) in cover.iter().enumerate() {
            if cover <= 0.0 {
                continue;
            }
            let (refill, reached) = (&mut self.refill[k], &mut self.reached[k]);
            if cover > *reached {
                // The fights in which it is turned to only now have not spent theirs.
                if *reached > 0.0 {
                    refill.restore(refill.coming() * (1.0 - *reached / cover));
                }
                *reached = cover;
            }
            room[k] = *reached * refill.at_hand();
            had += *reached * refill.coming();
            turns = refill.turns();
        }
        let most = self.stored * cover.iter().sum::<f64>();
        (room, turns * (most - had).max(0.0))
    }
}
