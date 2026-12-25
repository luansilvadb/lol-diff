//! How far each fighter is from being dead, in shares of its health bar.

use super::board::Board;
use super::constants::MAX_UNITS;
use super::roster::Roster;

use crate::input::StateKind;
use crate::model::amount::Live;

/// Where a fighter stands at the end of a step.
#[derive(Clone, Copy, Default)]
pub(crate) struct Standing {
    /// Share of its bar it has or is sure to get back.
    pub share: f64,
    /// Chance of being dead by now if the fight went on from here in many ways.
    pub dead: f64,
    /// Seconds by which something that keeps it from dying puts that death off, and in how many of
    /// the fights it does.
    pub delay: f64,
    pub delayed: f64,
}

impl Standing {
    /// `part` of the way from here to `later`.
    pub fn towards(self, later: Standing, part: f64) -> Standing {
        let between = |from: f64, to: f64| from + (to - from) * part;
        let share = between(self.share, later.share);
        Standing {
            share,
            // The curve of the share it is at, and whatever sets either end apart from it.
            dead: dead(share)
                + between(self.dead - dead(self.share), later.dead - dead(later.share)),
            delay: later.delay,
            delayed: later.delayed,
        }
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
        let full = (max * state.up).max(1.0e-9);
        let (share, dead) = if state.shelter > 0.0 {
            // Those in stasis and those who had none, each with its own health.
            let (stayed, away) = (state.stayed, 1.0 - state.stayed);
            let own = (health[i] - state.shelter).max(0.0) / (full * stayed).max(1.0e-9);
            let kept = state.shelter / (full * away).max(1.0e-9);
            let (one, two) = (
                expected(own + hopes.sure, later),
                expected(kept + hopes.sure, later),
            );
            (stayed * one.0 + away * two.0, stayed * one.1 + away * two.1)
        } else {
            expected(health[i] / full + hopes.sure, later)
        };
        let (delay, delayed) = if memory.undying > 0.0 {
            // As `cross` spends it.
            if memory.revives.iter().any(|unused| *unused > 0.0) {
                (unit.defense.undying.0 * memory.undying, 1.0)
            } else {
                (unit.defense.undying.0, memory.undying)
            }
        } else {
            (0.0, 1.0 - state.unspared)
        };
        all[i] = Standing {
            share: share * state.up,
            dead: 1.0 - state.up * (1.0 - dead),
            delay: state.kinds[StateKind::Undying as usize].max(delay),
            delayed,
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
            _ => self.sure += chance.min(1.0) * share,
        }
    }
}

/// The share of its bar someone will have and its chance of being dead, over the fights in which
/// each of the `hopes` is there and those in which it is not: a second life in one fight out of
/// five is not a fifth of a life in all of them.
fn expected(share: f64, hopes: &[(f64, f64)]) -> (f64, f64) {
    let Some((&(chance, more), rest)) = hopes.split_first() else {
        let share = share.clamp(0.0, 1.0);
        return (share, dead(share));
    };
    let (with, without) = (expected(share + more, rest), expected(share, rest));
    let mean = |with: f64, without: f64| without + chance * (with - without);
    (mean(with.0, without.0), mean(with.1, without.1))
}

/// Chance of someone brought down to this share of its bar ending up dead. The simulation is an
/// average: whoever it leaves with a sliver fell in many of the fights it stands for.
fn dead(share: f64) -> f64 {
    let missing = 1.0 - share;
    (missing * missing) * (missing * missing)
}
