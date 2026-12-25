//! The chance that a match is still going at a given minute.
//!
//! A log-logistic curve laid over the lengths of the 12 measured games (24 25 25 26 29 29 30 32
//! 38 41 41 46 minutes). No surrender at 15 or 20 was among them, so none is modelled.

/// No measured game ended before this.
const ONSET: f64 = 18.0;
const SCALE: f64 = 12.5;
const SHAPE: f64 = 3.2;

/// Chance that a match reaches `minute`.
pub fn ongoing(minute: f64) -> f64 {
    let past = (minute - ONSET).max(0.0) / SCALE;
    1.0 / (1.0 + past.powf(SHAPE))
}

/// Chance that a match going on at `now` is still going at `minute`.
pub fn ongoing_from(now: f64, minute: f64) -> f64 {
    ongoing(minute.max(now)) / ongoing(now)
}
