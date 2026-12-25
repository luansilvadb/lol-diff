//! How likely someone is to die in one fight, by the judge that weighs the purchases. A fight in
//! which nobody dies leaves no trace in a real match, so the number of fights is the one in which
//! as many people would die as really do.

/// Chance of dying in a lane trade, an encounter and a team fight, each at the minutes of
/// `DEADLY_AT`: fights grow deadlier as items and levels come.
pub type Deadly = [[f64; 3]; 3];

pub const DEADLY_AT: [f64; 3] = [5.0, 15.0, 25.0];

/// Where whoever asks has not measured it: what `coach` last did (`coach facts` prints it).
pub(super) const DEADLY: Deadly = [[0.06, 0.07, 0.13], [0.18, 0.21, 0.26], [0.17, 0.25, 0.36]];

/// Below this a chance is a fault of whoever measured it, and would make fights without end.
const LEAST: f64 = 0.02;

/// The chances at a minute, by scene.
pub(super) fn chance(deadly: &Deadly, minute: f64) -> [f64; 3] {
    let [first, middle, last] = DEADLY_AT;
    let minute = minute.clamp(first, last);
    let (at, from, to) = if minute < middle {
        (0, first, middle)
    } else {
        (1, middle, last)
    };
    let part = (minute - from) / (to - from);
    deadly.map(|by_minute| {
        let chance = by_minute[at] + (by_minute[at + 1] - by_minute[at]) * part;
        // A broken number is none.
        if chance.is_finite() {
            chance.max(LEAST)
        } else {
            1.0
        }
    })
}
