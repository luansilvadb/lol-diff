//! Healing against the step's damage. Regeneration and life steal flow as the damage does; heals
//! wait in reserve until health is missing.

use super::constants::{HEAL_WAIT, MAX_SIDE};
use super::ledger::{Deed, Ledger};
use super::pool::Pool;
use super::smooth::{ramp, Bounds};
use super::step::Step;
use super::tally::Tally;
use crate::model::amount::Live;
use crate::outcome::Source;

/// Heals waiting for health to be missing, all wasted together.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Reserve {
    pub pool: Pool,
    left: f64,
}

impl Reserve {
    /// Returns how much that is.
    fn add(&mut self, heals: &[f64; MAX_SIDE]) -> f64 {
        let new: f64 = heals.iter().sum();
        if new > 0.0 {
            let held = self.pool.total();
            self.left = (self.left * held + HEAL_WAIT * new) / (held + new);
            self.pool.put(heals);
        }
        new
    }

    fn fade(&mut self, dt: f64) {
        if self.left <= 0.0 {
            return;
        }
        let kept = (1.0 - dt / self.left).at_least(0.0);
        self.pool.by.iter_mut().for_each(|heal| *heal *= kept);
        self.left = (self.left - dt).at_least(0.0);
    }
}

/// `through` is the damage past the shields; `reached` gets the health at the end of the step.
pub(crate) fn mend<L: Ledger>(
    step: &mut Step<L>,
    j: usize,
    through: f64,
    tally: &mut Tally,
    reached: &mut f64,
) {
    let roster = step.roster;
    // Only in the fights in which it still stands is there anything to heal.
    let up = step.board.state[j].up;
    let max = (roster.units[j].stats.health + step.board.state[j].extra) * up;
    let team = roster.team(roster.side(j));
    let dt = step.dt;
    let state = &mut step.board.state[j];
    // The dead are not healed back.
    let living = ramp(state.health / max.at_least(1.0e-9), 0.0, 0.01);
    let kept = step.view[j].healed * living;
    let sustain =
        roster.units[j].stats.health_per_5 / 5.0 * dt * roster.stretch * up + tally.leech[j];
    if L::ACTIVE {
        step.ledger.add(j, Source::Sustain, Deed::Aid, sustain);
    }
    // Netted against the step's damage: both flow during the same seconds.
    let hurt = state.health - through;
    let healed = (hurt + sustain * kept).at_most(max);
    if sustain > 0.0 && kept > 0.0 {
        tally.prevented[j] += (healed - hurt).at_least(0.0);
    }

    let (heals, own) = (&step.inbox[j].heal, roster.local(j));
    let given = state.mending.add(heals) - heals[own];
    let mut drawn = [0.0; MAX_SIDE];
    let wanted = (max - healed).at_least(0.0) / kept.at_least(1.0e-9);
    let from_reserve = state.mending.pool.absorb(wanted, &mut drawn);
    state.mending.fade(dt);
    for (slot, part) in drawn.iter().take(team.len()).enumerate() {
        tally.prevented[team.start + slot] += part * kept;
    }
    let alone = state.health - healed - drawn[own] * kept;
    let others = (from_reserve - drawn[own]) * kept;
    state.spared = others.at_most(alone).at_least(0.0);
    *reached = healed + from_reserve * kept;
    state.pool += (*reached - hurt).at_least(0.0) / max.at_least(1.0e-9);
    step.board.nursed[roster.side(j)] += given * kept;
    // Regeneration and life steal past full health, which a fighter may keep as a shield.
    let past = (hurt + sustain * kept - max).at_least(0.0);
    overheal(step, j, (*reached, max), past);
}

/// What the shields of someone, and the healing it has had no need for yet, spare it of the `extra`
/// damage first aimed at another: its own was settled without it.
pub(crate) fn soak<L: Ledger>(step: &mut Step<L>, j: usize, extra: f64, tally: &mut Tally) -> f64 {
    if extra <= 0.0 {
        return 0.0;
    }
    let team = step.roster.team(step.roster.side(j));
    let kept = step.view[j].healed;
    let state = &mut step.board.state[j];
    let (mut credit, mut drawn) = ([0.0; MAX_SIDE], [0.0; MAX_SIDE]);
    let barred = extra.at_most(state.barrier);
    state.barrier -= barred;
    let shielded = barred + state.shields.absorb(extra - barred, &mut credit);
    let healed = kept
        * state
            .mending
            .pool
            .absorb((extra - shielded) / kept, &mut drawn);
    tally.prevented[j] += barred;
    for (slot, (shield, heal)) in credit.iter().zip(drawn).take(team.len()).enumerate() {
        tally.prevented[team.start + slot] += shield + kept * heal;
    }
    shielded + healed
}

/// What would be wasted at full health is kept as a shield, up to its cap.
fn overheal<L: Ledger>(step: &mut Step<L>, j: usize, (health, max): (f64, f64), past: f64) {
    let roster = step.roster;
    let Some(cap) = &roster.units[j].defense.overheal else {
        return;
    };
    let state = &mut step.board.state[j];
    let spare = state.mending.pool.total();
    if health < max || past + spare <= 0.0 {
        return;
    }
    let mut room = cap.typical(&Live::default(), j) - state.shields.total();
    let mut given = Pool::default();
    let own = past.at_most(room).at_least(0.0);
    given.by[roster.local(j)] = own;
    room -= own;
    if spare > 0.0 {
        let part = room.at_most(spare).at_least(0.0) / spare;
        for (slot, heal) in given.by.iter_mut().zip(&mut state.mending.pool.by) {
            *slot += *heal * part;
            *heal *= 1.0 - part;
        }
    }
    state.shields.feed(&given, past + spare, HEAL_WAIT);
}
