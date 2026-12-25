//! What is read off the fight: how long it lasted, how a short trade went and who did what.

use super::constants::MAX_UNITS;
use super::roster::Roster;
use super::tally::Tally;
use crate::outcome::Contribution;

/// Seconds of blows that make a short trade: one rotation, then both back off.
const TRADE_SECONDS: f64 = 3.0;

#[derive(Default)]
pub(crate) struct Measure {
    /// Seconds during which both teams were standing.
    pub fought: f64,
    /// Seconds each team would still last once the fight stops.
    pub surplus: [f64; 2],
    /// Share of its health each team lost while both were standing.
    lost: [f64; 2],
    engaged: f64,
    trade: Option<[f64; 2]>,
    pub done: [Contribution; MAX_UNITS],
    start: [f64; 2],
}

impl Measure {
    pub fn new(health: [f64; 2]) -> Self {
        Self {
            start: health,
            ..Self::default()
        }
    }

    /// Adds `share` of a step of `dt` seconds, `span` being the two, at whose end each team had
    /// `health` left. `contact` is how much of the step the two sides could reach each other.
    pub fn add(
        &mut self,
        roster: &Roster,
        tally: &Tally,
        control: &[f64; MAX_UNITS],
        health: [f64; 2],
        contact: f64,
        span: (f64, f64),
    ) {
        let (dt, share) = span;
        for (i, done) in self.done.iter_mut().enumerate().take(roster.units.len()) {
            done.damage_dealt += tally.dealt[i] * share;
            done.damage_absorbed += tally.taken[i] * share;
            done.damage_prevented += tally.prevented[i] * share;
            done.control_seconds += control[i] * share;
        }
        self.fought += dt * share;
        let lost = [0, 1].map(|side| {
            let start = self.start[side].max(1.0);
            ((self.start[side] - health[side]) / start).clamp(0.0, 1.0)
        });
        // The trade starts at first contact, so walking up faster does not count against anyone.
        // Counted by reach, not by whether any damage showed up, so that a fiftieth of a blow does
        // not count as a whole step of trading.
        let engaged = dt * share * contact;
        if self.trade.is_none() && self.engaged + engaged >= TRADE_SECONDS {
            let part = ((TRADE_SECONDS - self.engaged) / engaged).clamp(0.0, 1.0);
            self.trade = Some([0, 1].map(|s| self.lost[s] + (lost[s] - self.lost[s]) * part));
        }
        self.engaged += engaged;
        self.lost = lost;
    }

    /// Share of health each team lost in the short trade.
    pub fn trade(&self) -> [f64; 2] {
        self.trade.unwrap_or(self.lost)
    }
}
