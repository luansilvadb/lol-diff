//! What is read off the fight: how long it lasted, how a short trade went and who did what.

use super::constants::{DYING_BAND, MAX_UNITS};
use super::roster::{Board, Roster};
use super::smooth::mean_ramp;
use super::surplus::surplus;
use super::tally::Tally;
use super::turn::Step;
use crate::outcome::Contribution;

/// Damage per second from which the two sides count as trading.
const CONTACT_RATE: f64 = 10.0;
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
    held: [f64; 2],
}

impl Measure {
    pub fn new(health: [f64; 2]) -> Self {
        Self {
            start: health,
            held: health,
            ..Self::default()
        }
    }

    /// `before` is each fighter's health (pending revives included) when the step began.
    pub fn add(&mut self, step: &Step, tally: &Tally, before: &[f64; MAX_UNITS], dt: f64) {
        let real = step.picture.team_alive[0].min(step.picture.team_alive[1]);
        let mut total = 0.0;
        let mut lost = self.lost;
        let mut standing: [f64; 2] = [0.0; 2];
        for side in 0..2 {
            let mut health = 0.0;
            for i in step.roster.team(side) {
                let state = &step.board.state[i];
                let band = DYING_BAND * step.roster.units[i].stats.health;
                let after = if state.health > 0.0 {
                    state.health
                } else {
                    tally.reached[i].min(0.0)
                } + state.revive_health;
                standing[side] = standing[side].max(mean_ramp(before[i], after, band));
                health += state.health + state.revive_health;
                total += tally.taken[i];
                let done = &mut self.done[i];
                done.damage_dealt += tally.dealt[i] * real;
                done.damage_absorbed += tally.taken[i] * real;
                done.damage_prevented += tally.prevented[i] * real;
                done.control_seconds += step.control[i] * real;
            }
            if self.start[side] > 0.0 {
                lost[side] += real * (self.held[side] - health) / self.start[side];
            }
            self.held[side] = health;
        }
        self.fought += dt * standing[0].min(standing[1]);
        // The trade starts at first contact, so walking up faster does not count against anyone.
        // Judged per second, or the length of a step would decide what counts as contact.
        let engaged = dt * (total / (dt * CONTACT_RATE)).min(1.0);
        if self.trade.is_none() && self.engaged + engaged >= TRADE_SECONDS {
            let part = ((TRADE_SECONDS - self.engaged) / engaged).clamp(0.0, 1.0);
            self.trade = Some([0, 1].map(|s| self.lost[s] + (lost[s] - self.lost[s]) * part));
        }
        self.engaged += engaged;
        self.lost = lost;
    }

    /// Takes `share` of the final balance from the current state. The balance is read as the
    /// weaker team falls, not at one instant, so a sliver of health left over changes little.
    pub fn close(&mut self, roster: &Roster, board: &Board, share: f64) {
        if share > 0.0 {
            for (side, total) in self.surplus.iter_mut().enumerate() {
                *total += share * surplus(roster, board, side);
            }
        }
    }

    /// Share of health each team lost in the short trade.
    pub fn trade(&self) -> [f64; 2] {
        self.trade
            .unwrap_or(self.lost)
            .map(|lost| lost.clamp(0.0, 1.0))
    }
}
