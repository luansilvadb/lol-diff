//! What is read off the fight: what it is expected to cost each fighter, and who did what.
//! Everything counts by the chance of the fight still going on when it happened.

use super::clock::Clock;
use super::constants::MAX_UNITS;
use super::roster::Roster;
use super::standing::Standing;
use super::tally::Tally;
use crate::outcome::Contribution;

/// Seconds reported for a side the other can hardly hurt.
const LONGEST: f64 = 120.0;

#[derive(Default)]
pub(crate) struct Measure {
    /// Seconds simulated: until a side fell or the fight was surely over.
    fought: f64,
    /// Share of all its health each side was left without.
    lost: [f64; 2],
    /// Share of its health bar each fighter lost, healing given back.
    bars: [f64; MAX_UNITS],
    pub done: [Contribution; MAX_UNITS],
    start: [f64; 2],
    /// How each fighter stood, `dead` being the most it ever was.
    stood: [Standing; MAX_UNITS],
}

/// What was read off one step.
pub(crate) struct Seen<'a> {
    pub tally: &'a Tally,
    pub control: &'a [f64; MAX_UNITS],
    /// Seconds of it that were fought, as a share of the step for what was tallied.
    pub seconds: f64,
    pub share: f64,
    /// The same for each side's health: a side that fell is read where it fell.
    pub parts: [f64; 2],
    /// How much what each side loses in the step counts: the chance of the fight having got there
    /// with that side still in it. `clock` tells the first part alone, at the end of the step.
    pub chance: [f64; 2],
    pub so_far: f64,
    pub clock: &'a Clock,
}

impl Measure {
    /// `stood` is how the fighters start, `health` the sum of each side.
    pub fn new(stood: [Standing; MAX_UNITS], health: [f64; 2]) -> Self {
        Self {
            start: health,
            stood,
            ..Self::default()
        }
    }

    /// Adds a step at whose end, uncut, the fighters stood like `now`; the sides had `health` when
    /// it was cut. Returns how many of each side died in it, as `Standing::dead` counts them.
    pub fn add(
        &mut self,
        roster: &Roster,
        seen: &Seen,
        now: &[Standing; MAX_UNITS],
        health: [f64; 2],
    ) -> [f64; 2] {
        let mut fallen = [0.0; 2];
        for (i, done) in self.done.iter_mut().enumerate().take(roster.units.len()) {
            let side = roster.side(i);
            let own = seen.chance[side];
            // What it does to the other side counts as that side's losses do.
            let (given, kept) = (seen.share * seen.chance[1 - side], seen.share * own);
            done.damage_dealt += seen.tally.dealt[i] * given;
            done.control_seconds += seen.control[i] * given;
            done.damage_absorbed += seen.tally.taken[i] * kept;
            done.damage_prevented += seen.tally.prevented[i] * kept;
            let stood = &mut self.stood[i];
            let mut now = stood.towards(now[i], seen.parts[side]);
            now.dead = now.dead.max(stood.dead);
            fallen[side] += now.dead - stood.dead;
            self.bars[i] += (stood.share - now.share) * own;
            // A death put off is one that many fights never get to.
            let put_off = if now.delay > 0.0 && seen.so_far > 0.0 {
                1.0 - now.delayed * (1.0 - seen.clock.after(now.delay) / seen.so_far)
            } else {
                1.0
            };
            done.deaths += (now.dead - stood.dead) * own * put_off;
            *stood = now;
        }
        self.fought += seen.seconds;
        self.lost = [0, 1].map(|side| {
            let start = self.start[side].max(1.0);
            ((start - health[side]) / start).clamp(0.0, 1.0)
        });
        fallen
    }

    /// Bars of health the fight is expected to cost a side so far, deaths at their price.
    pub fn loss(&self, roster: &Roster, side: usize) -> f64 {
        let price = roster.tuning.death_price;
        let each = |i: usize| self.bars[i] + price * self.done[i].deaths;
        roster.team(side).map(each).sum()
    }

    /// Seconds a side lasts at the pace of the fight, if nobody leaves.
    pub fn lasts(&self, side: usize) -> f64 {
        (self.fought / self.lost[side].max(1.0e-9)).min(LONGEST)
    }
}
