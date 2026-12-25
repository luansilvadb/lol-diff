//! Uses that run out and come back. A spent one is back a whole cooldown after it was spent. A tank
//! that fills while the first use is still at hand would give over half a use more in every fight,
//! and the second one half a cooldown early.

use super::trail::Trail;

/// What a fight has of one ability or effect with a cooldown. Time is counted in cooldowns, so that
/// haste gained on the way only makes it run faster.
#[derive(Clone, Debug, Default)]
pub(crate) struct Refill {
    /// Uses at hand.
    charge: f64,
    /// Cooldowns gone by.
    clock: f64,
    /// When, within the step, what is at hand began to be there, on average.
    since: f64,
    /// From being spent to being back: a cooldown, and what the cast takes before it starts.
    lag: f64,
    /// How many times over what is at hand comes back within the step.
    turns: f64,
    /// Uses spent and uses back, since before the fight.
    spent: f64,
    back: f64,
    /// Charges come back one at a time.
    queues: bool,
    trail: Trail,
}

impl Refill {
    /// `ready` uses out of `stored`. In the fights in which one is missing, it has any part of the
    /// rest of its cooldown to go. `wind_up` is the share of a cooldown that goes by before it
    /// starts.
    pub fn new(ready: f64, stored: f64, wind_up: f64) -> Self {
        let missing = (stored - ready).max(0.0);
        let lag = 1.0 + wind_up;
        let mut trail = Trail::default();
        if missing > 0.0 {
            let first = missing.min(lag);
            trail.add((-lag, 0.0), (first - lag, first));
            trail.add((first - lag, first), (0.0, missing));
        }
        Self {
            charge: ready,
            lag,
            turns: 1.0,
            spent: missing,
            queues: stored > 1.0,
            trail,
            ..Self::default()
        }
    }

    /// Lets this share of a cooldown go by.
    #[inline]
    pub fn pass(&mut self, share: f64) {
        let before = self.clock;
        self.clock += share;
        self.turns = (share / self.lag).max(1.0);
        self.since = before;
        let when = self.clock - self.lag;
        if self.back >= self.spent || !self.trail.reaches(when) {
            return;
        }
        let (mut back, middle) = self.trail.read(self.back, when);
        if self.queues {
            // The one before it has to be back first.
            let mut ahead = 1.0;
            while back > self.back && ahead <= self.clock {
                let turn = self.trail.by_then(when - ahead) + ahead;
                back = back.min(turn);
                ahead += 1.0;
            }
            back = back.min(self.clock.max(self.back));
        }
        let new = (back - self.back).max(0.0);
        self.back += new;
        self.charge += new;
        if new > 0.0 {
            // What only came back late in a long step cannot be spent before that, or every
            // cooldown would start half a step early.
            let first = 2.0 * (middle + self.lag) - self.clock;
            self.since += new / self.charge * (first - before).max(0.0);
        }
    }

    /// Uses that can be spent in the current step. A step longer than the cooldown holds more than
    /// there are at once.
    #[inline]
    pub fn at_hand(&self) -> f64 {
        self.charge * self.turns
    }

    /// Takes `uses`, evenly over what is left of the current step since they were there.
    pub fn spend(&mut self, uses: f64) {
        if uses <= 0.0 {
            return;
        }
        let before = (self.since, self.spent);
        self.spent += uses;
        self.trail.add(before, (self.clock, self.spent));
        let kept = uses / self.turns;
        self.back += uses - kept;
        self.charge = (self.charge - kept).max(0.0);
    }

    /// Brings what is coming back nearer by this share of a cooldown.
    pub fn hurry(&mut self, share: f64) {
        self.clock += share;
    }

    /// The same by a share of what is still to go, on average.
    pub fn hurry_part(&mut self, part: f64) {
        let coming = self.spent - self.back;
        if coming <= 0.0 {
            return;
        }
        let left = self.trail.ahead(self.back, self.clock - self.lag) / coming;
        self.hurry(part * left);
    }

    /// Gives back up to `uses` of the spent ones at once.
    pub fn restore(&mut self, uses: f64) {
        let coming = self.spent - self.back;
        if coming <= 0.0 || uses <= 0.0 {
            return;
        }
        let given = uses.min(coming);
        self.charge += given;
        self.trail.keep(1.0 - given / coming, self.back);
        self.spent -= given;
    }
}
