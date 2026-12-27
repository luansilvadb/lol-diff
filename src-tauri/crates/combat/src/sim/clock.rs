//! How likely the fight is to be still going on. Real fights end before a side is wiped out:
//! people leave, others arrive, the objective falls. So what happens at each moment counts by the
//! chance of the fight ever getting there, over the seconds the two sides have been in contact.

use std::f64::consts::LN_2;

/// Chance below which a fight counts as over. It is taken off the whole curve, so that stopping
/// there is not a jump.
const OVER: f64 = 0.08;

pub(crate) struct Clock {
    /// Seconds of contact by which half of the fights are over.
    half: f64,
    spent: f64,
    /// The last seconds that went by.
    last: f64,
    chance: f64,
}

impl Clock {
    pub fn new(half: f64) -> Self {
        Self {
            half: half.max(0.1),
            spent: 0.0,
            last: 0.0,
            chance: 1.0,
        }
    }

    /// Lets `seconds` of contact pass and returns the average chance over them.
    pub fn pass(&mut self, seconds: f64) -> f64 {
        self.last = seconds.max(0.0);
        if seconds <= 0.0 {
            return self.chance;
        }
        let from = self.chance;
        let middle = self.at(self.spent + 0.5 * seconds);
        self.spent += seconds;
        self.chance = self.at(self.spent);
        (from + 4.0 * middle + self.chance) / 6.0
    }

    /// The average chance of the fight still going on `seconds` after what happens at any moment of
    /// those that went by last.
    pub fn later(&self, seconds: f64) -> f64 {
        let from = self.spent - self.last + seconds;
        let middle = self.at(from + 0.5 * self.last);
        (self.at(from) + 4.0 * middle + self.at(from + self.last)) / 6.0
    }

    /// The chance of it still going on `seconds` after those began.
    pub fn since(&self, seconds: f64) -> f64 {
        self.at(self.spent - self.last + seconds)
    }

    pub fn over(&self) -> bool {
        self.chance <= 0.0
    }

    /// Flat at first and ever steeper: hardly any fight ends with the first blow.
    fn at(&self, spent: f64) -> f64 {
        let part = spent / self.half;
        (((-LN_2 * part * part).exp() - OVER) / (1.0 - OVER)).max(0.0)
    }
}
