//! When a player is back at the shop. Gold is only worth something there.

/// Minutes until the next trip back for a player who is not in base now.
pub(crate) const FIRST_WAIT: f64 = 1.0;
/// Trips are this far apart early on, and this much closer from minute 10 to minute 30.
const EARLY_GAP: f64 = 3.5;
const GAP_SHRINK: f64 = 1.0;
/// More trips than any match has: a clock that is broken must not be followed for ever.
const MOST: usize = 100;

/// Minutes between one trip and the next.
pub fn visit_gap(minute: f64) -> f64 {
    EARLY_GAP - GAP_SHRINK * ((minute - 10.0) / 20.0).clamp(0.0, 1.0)
}

pub(crate) fn visit_times(first: f64, until: f64) -> Vec<f64> {
    let mut times = Vec::new();
    let mut at = first;
    while at <= until && times.len() < MOST {
        times.push(at);
        at += visit_gap(at);
    }
    times
}
