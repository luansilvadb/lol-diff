//! What is read off the fight: what it is expected to cost each fighter, and who did what.
//! Everything counts by the chance of the fight still going on when it happened.

use super::clock::Clock;
use super::constants::MAX_UNITS;
use super::haunt::{self, Haunting};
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
    /// How close to dead each fighter comes out of the fights it survives.
    close: [f64; MAX_UNITS],
    pub done: [Contribution; MAX_UNITS],
    start: [f64; 2],
    /// How each fighter stood, and the most its chance of being dead ever was: healing brings back
    /// only those who are not.
    stood: [Standing; MAX_UNITS],
    dead: [f64; MAX_UNITS],
    /// How close to dead that leaves each one, and in how many of the fights a side has someone.
    near: [f64; MAX_UNITS],
    left: [f64; 2],
    pub haunt: Haunting,
}

/// What was read off one step.
pub(crate) struct Seen<'a> {
    pub tally: &'a Tally,
    pub control: &'a [f64; MAX_UNITS],
    /// Attacks made and keys used.
    pub acted: &'a [[f64; MAX_UNITS]; 2],
    /// How surely each fighter has given or taken a blow by now.
    pub begun: &'a [f64; MAX_UNITS],
    /// Seconds of it that were fought, as a share of the step for what was tallied.
    pub seconds: f64,
    pub share: f64,
    /// The length of the whole step.
    pub whole: f64,
    /// The same for each side's health: a side that fell is read where it fell.
    pub parts: [f64; 2],
    /// The chance of the fight having got there, and of each side not having left it by then.
    /// `clock` tells the first at the end of the step.
    pub so_far: f64,
    pub still: [f64; 2],
    pub clock: &'a Clock,
}

impl Measure {
    /// `stood` is how the fighters start, `health` the sum of each side.
    pub fn new(stood: [Standing; MAX_UNITS], health: [f64; 2]) -> Self {
        Self {
            start: health,
            near: stood.map(|now| close(&now, 0.0)),
            left: [1.0; 2],
            stood,
            ..Self::default()
        }
    }

    /// Adds a step at whose end, uncut, the fighters stood like `now`; the sides had `health` when
    /// it was cut. Returns how many of each side died in it, over all the fights, and how much what
    /// each side lost in it counted.
    pub fn add(
        &mut self,
        roster: &Roster,
        seen: &Seen,
        now: &[Standing; MAX_UNITS],
        health: [f64; 2],
    ) -> ([f64; 2], [f64; 2]) {
        let (stood, before) = (self.stood, self.dead);
        let after = self.end(roster, seen.parts, now);
        haunt::pass(roster, &mut self.haunt, (&before, &after), seen.whole);
        let left = some_left(roster, &after, &self.haunt);
        // A side loses only what someone on the other is still there to take: of two that fall
        // together, on average each falls to the other in half of the fights.
        let there = [0, 1].map(|side| 0.5 * (self.left[side] + left[side]));
        let chance = [0, 1].map(|side| seen.so_far * seen.still[side] * there[1 - side]);
        self.left = left;
        let mut fallen = [0.0; 2];
        for (i, done) in self.done.iter_mut().enumerate().take(roster.units.len()) {
            let side = roster.side(i);
            let own = chance[side];
            // What it does to the other side counts as that side's losses do.
            let (given, kept) = (seen.share * chance[1 - side], seen.share * own);
            done.damage_dealt += seen.tally.dealt[i] * given;
            done.control_seconds += seen.control[i] * given;
            done.damage_absorbed += seen.tally.taken[i] * kept;
            done.damage_prevented += seen.tally.prevented[i] * kept;
            let (stood, now) = (&stood[i], &self.stood[i]);
            let (before, dead) = (before[i], after[i]);
            fallen[side] += dead - before;
            let alive = given * (1.0 - 0.5 * (before + dead));
            done.attacks += seen.acted[0][i] * alive;
            done.casts += seen.acted[1][i] * alive;
            done.seconds += seen.whole * seen.begun[i] * alive;
            self.bars[i] += (stood.share - now.share) * own;
            let near = close(now, dead);
            self.close[i] += (near - self.near[i]) * own;
            self.near[i] = near;
            // A death put off is one that many fights never get to.
            let put_off = stood.put_off(seen.clock, seen.so_far);
            // In those it is still up, with nothing left.
            done.deaths += (dead - before) * own * put_off;
            self.close[i] += (dead - before) * own * (1.0 - put_off);
        }
        self.dead = after;
        self.fought += seen.seconds;
        self.lost = [0, 1].map(|side| {
            let start = self.start[side].max(1.0);
            ((start - health[side]) / start).clamp(0.0, 1.0)
        });
        (fallen, chance)
    }

    /// Moves everyone to where the step leaves them. Returns the chance of each being dead by then.
    fn end(
        &mut self,
        roster: &Roster,
        parts: [f64; 2],
        now: &[Standing; MAX_UNITS],
    ) -> [f64; MAX_UNITS] {
        let mut dead = self.dead;
        for (i, dead) in dead.iter_mut().enumerate().take(roster.units.len()) {
            self.stood[i] = self.stood[i].towards(now[i], parts[roster.side(i)]);
            *dead = dead.max(self.stood[i].toll.dead);
        }
        dead
    }

    /// What the fight is expected to cost a side, in deaths: health lost and got back, or that
    /// nobody ends up missing, costs nothing.
    pub fn loss(&self, roster: &Roster, side: usize) -> f64 {
        let each = |i: usize| self.done[i].deaths + roster.close_call * self.close[i];
        roster.team(side).map(each).sum()
    }

    /// How far down a side is so far, in health bars and as many for its dead: what both see.
    pub fn down(&self, roster: &Roster, side: usize) -> f64 {
        let each = |i: usize| self.bars[i] + self.done[i].deaths;
        roster.team(side).map(each).sum()
    }

    /// Seconds a side lasts at the pace of the fight, if nobody leaves.
    pub fn lasts(&self, side: usize) -> f64 {
        (self.fought / self.lost[side].max(1.0e-9)).min(LONGEST)
    }
}

/// In how many of the fights each side has someone left, or someone still acting past its death.
fn some_left(roster: &Roster, dead: &[f64; MAX_UNITS], haunt: &Haunting) -> [f64; 2] {
    let gone = |i: usize| (dead[i] - haunt[i].uses).max(0.0);
    [0, 1].map(|side| 1.0 - roster.team(side).map(gone).product::<f64>())
}

/// How close to dead someone is, over the fights in which it is not, `dead` being those it is.
fn close(stood: &Standing, dead: f64) -> f64 {
    let toll = &stood.toll;
    let alive = (1.0 - toll.dead).max(1.0e-9);
    ((toll.near - toll.dead) * (1.0 - dead) / alive).max(0.0)
}
