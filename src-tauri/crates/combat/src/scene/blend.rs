//! Turns what was measured into the figures of a scene.

use crate::sim::measure::Measure;
use crate::sim::roster::Roster;

/// Seconds that a death is worth. Every margin is a difference of deaths times this.
const DEATH_SECONDS: f64 = 20.0;

#[derive(Clone, Copy, Default)]
pub(crate) struct Reading {
    pub margin: f64,
    pub time_to_kill: f64,
    pub time_to_die: f64,
}

pub(crate) fn read(roster: &Roster, measure: &Measure) -> Reading {
    let [mine, theirs] = [0, 1].map(|side| measure.loss(roster, side));
    Reading {
        margin: DEATH_SECONDS * (theirs - mine),
        time_to_kill: measure.lasts(1) * roster.stretch,
        time_to_die: measure.lasts(0) * roster.stretch,
    }
}
