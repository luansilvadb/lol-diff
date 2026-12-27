//! How far each fighter is from being dead, in shares of its health bar.

use super::board::Board;
use super::chance::{Quarters, Toll};
use super::clock::Clock;
use super::constants::MAX_UNITS;
use super::roster::Roster;
use super::smooth::Bounds;

use crate::input::StateKind;
use crate::model::amount::Live;

/// Where a fighter stands at the end of a step.
#[derive(Clone, Copy, Default)]
pub(crate) struct Standing {
    /// Share of its bar it has or is sure to get back.
    pub share: f64,
    /// What there was to lose until now: see `State::pool`.
    pub pool: f64,
    /// What that means over the many fights this one is the average of.
    pub toll: Toll,
    /// Seconds for which it still cannot die, those by which something not used yet puts its death
    /// off, and in how many of the fights that is there.
    pub safe: f64,
    pub delay: f64,
    pub delayed: f64,
    /// How sharp its curve of deaths is: `chance::sharpness`.
    pub sharp: Quarters,
}

const FALLEN: Toll = Toll {
    dead: 1.0,
    near: 1.0,
};

impl Standing {
    /// `part` of the way from here to `later`.
    pub fn towards(self, later: Standing, part: f64) -> Standing {
        if part >= 1.0 {
            return later;
        }
        let between = |from: f64, to: f64| from + (to - from) * part;
        let (share, pool) = (
            between(self.share, later.share),
            between(self.pool, later.pool),
        );
        Standing {
            share,
            pool,
            // The curve of the share it is at, and whatever sets either end apart from it.
            toll: {
                let sharp = later.sharp;
                let here = Toll::at(share, pool, sharp);
                let from = Toll::at(self.share, self.pool, sharp);
                let to = Toll::at(later.share, later.pool, sharp);
                Toll {
                    dead: here.dead
                        + between(self.toll.dead - from.dead, later.toll.dead - to.dead),
                    near: here.near
                        + between(self.toll.near - from.near, later.toll.near - to.near),
                }
            },
            safe: later.safe,
            delay: later.delay,
            delayed: later.delayed,
            sharp: later.sharp,
        }
    }

    /// Of the fights that got to its death in the step that begins like this, a chance of `now`, the
    /// share that are still there when it comes, put off.
    pub fn put_off(&self, clock: &Clock, now: f64) -> f64 {
        if now <= 0.0 || self.safe.at_least(self.delay) <= 0.0 {
            return 1.0;
        }
        let safe = clock.since(self.safe).at_most(now);
        let later = clock.later(self.delay).at_most(safe);
        (safe + self.delayed * (later - safe)) / now
    }
}

/// `health` is each fighter's health.
pub(crate) fn standing(
    roster: &Roster,
    board: &Board,
    health: &[f64; MAX_UNITS],
) -> [Standing; MAX_UNITS] {
    let mut all = [Standing::default(); MAX_UNITS];
    for (i, unit) in roster.units.iter().enumerate() {
        let sharp = roster.sharp[roster.side(i)];
        let (state, memory) = (&board.state[i], &board.memory[i]);
        let max = unit.stats.health + state.extra;
        // A heal or a second life still to come counts from the start: the moment it is handed
        // out must not be a jump, and losing what it will give back costs nothing.
        let mut hopes = Hopes::default();
        for (&chance, line) in memory.lifelines.iter().zip(&unit.defense.lifelines) {
            if chance > 0.0 {
                let power = 1.0 + unit.stats.heal_shield_power;
                let heal = line.heal.user(&Live::default());
                hopes.add(
                    chance,
                    line.heal.on(heal, i, 1.0 - line.below) * power / max,
                );
            }
        }
        for (&chance, life) in memory.revives.iter().zip(&unit.defense.revives) {
            hopes.add(chance, life.share);
        }
        let later = &hopes.list[..hopes.count];
        let full = (max * state.up).at_least(1.0e-9);
        let pool = state.pool + hopes.sure;
        let (share, toll) = if state.shelter > 0.0 {
            // Those in stasis and those who had none, each with its own health.
            let (stayed, away) = (state.stayed, 1.0 - state.stayed);
            let own = (health[i] - state.shelter).at_least(0.0) / (full * stayed).at_least(1.0e-9);
            let kept = state.shelter / (full * away).at_least(1.0e-9);
            let (one, two) = (
                expected(own + hopes.sure, pool, later, sharp),
                expected(kept + hopes.sure, pool, later, sharp),
            );
            (stayed * one.0 + away * two.0, two.1.mix(one.1, stayed))
        } else {
            expected(health[i] / full + hopes.sure, pool, later, sharp)
        };
        let (delay, delayed) = if memory.undying > 0.0 {
            // As `cross` spends it.
            if memory.revives.iter().any(|unused| *unused > 0.0) {
                (unit.defense.undying.0 * memory.undying, 1.0)
            } else {
                (unit.defense.undying.0, memory.undying)
            }
        } else {
            (0.0, 0.0)
        };
        all[i] = Standing {
            share: share * state.up,
            pool,
            toll: FALLEN.mix(toll, state.up),
            safe: state.kinds.left[StateKind::Undying as usize],
            delay,
            delayed,
            sharp,
        };
    }
    all
}

/// What may still come to give health back, in shares of the bar.
#[derive(Default)]
struct Hopes {
    /// What is there in every fight.
    sure: f64,
    /// What is there in some: in how many, and how much.
    list: [(f64, f64); 4],
    count: usize,
}

impl Hopes {
    fn add(&mut self, chance: f64, share: f64) {
        if chance <= 0.0 || share <= 0.0 {
            return;
        }
        match self.list.get_mut(self.count) {
            Some(slot) if chance < 1.0 => {
                *slot = (chance, share);
                self.count += 1;
            }
            _ => self.sure += chance.at_most(1.0) * share,
        }
    }
}

/// The share of its bar someone will have and what that costs it, over the fights in which
/// each of the `hopes` is there and those in which it is not: a second life in one fight out of
/// five is not a fifth of a life in all of them.
fn expected(share: f64, pool: f64, hopes: &[(f64, f64)], sharp: Quarters) -> (f64, Toll) {
    let Some((&(chance, more), rest)) = hopes.split_first() else {
        let share = share.at_least(0.0);
        return (share, Toll::at(share, pool, sharp));
    };
    let with = expected(share + more, pool + more, rest, sharp);
    let without = expected(share, pool, rest, sharp);
    let share = without.0 + chance * (with.0 - without.0);
    (share, without.1.mix(with.1, chance))
}
