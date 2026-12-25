//! Turns what was measured into the figures of a scene.

use crate::sim::measure::Measure;
use crate::sim::roster::Roster;

/// Seconds that a health bar is worth. Every margin is a difference of bars times this.
const BAR_SECONDS: f64 = 10.0;

#[derive(Clone, Copy, Default)]
pub(crate) struct Reading {
    pub margin: f64,
    pub time_to_kill: f64,
    pub time_to_die: f64,
}

pub(crate) fn read(roster: &Roster, measure: &Measure) -> Reading {
    let [mine, theirs] = [0, 1].map(|side| measure.loss(roster, side));
    Reading {
        margin: BAR_SECONDS * (theirs - mine),
        time_to_kill: measure.lasts(1),
        time_to_die: measure.lasts(0),
    }
}
