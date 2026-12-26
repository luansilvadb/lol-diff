//! Healing against the step's damage. Regeneration and life steal flow as the damage does; heals
//! wait in reserve until health is missing.

use super::constants::{HEAL_WAIT, MAX_SIDE};
use super::ledger::{Deed, Ledger};
use super::smooth::{covered, ramp, Bounds};
use super::step::Step;
use super::tally::Tally;
use crate::model::amount::Live;
use crate::outcome::Source;
use crate::rules::sustain::wounded;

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
    let kept = wounded(covered(state.wounded_left, dt)) * living;
    let own = roster.units[j].stats.health_per_5 / 5.0 * dt * roster.stretch * up + tally.leech[j];
    if L::ACTIVE {
        step.ledger.add(j, Source::Sustain, Deed::Aid, own);
    }
    // Netted against the step's damage: both flow during the same seconds.
    let hurt = state.health - through;
    let healed = (hurt + own * kept).at_most(max);
    if own > 0.0 && kept > 0.0 {
        tally.prevented[j] += (healed - hurt).at_least(0.0);
    }

    state.mending.add(&step.inbox[j].heal, HEAL_WAIT);
    let mut drawn = [0.0; MAX_SIDE];
    let wanted = (max - healed).at_least(0.0) / kept.at_least(1.0e-9);
    let from_reserve = state.mending.absorb(wanted, &mut drawn);
    state.mending.fade(dt);
    for (slot, part) in drawn.iter().take(team.len()).enumerate() {
        tally.prevented[team.start + slot] += part * kept;
    }
    *reached = healed + from_reserve * kept;
    state.pool += (*reached - hurt).at_least(0.0) / max.at_least(1.0e-9);
    // Regeneration and life steal past full health, which a fighter may keep as a shield.
    let past = (hurt + own * kept - max).at_least(0.0);
    overheal(step, j, (*reached, max), past);
}

/// What would be wasted at full health is kept as a shield, up to its cap.
fn overheal<L: Ledger>(step: &mut Step<L>, j: usize, (health, max): (f64, f64), past: f64) {
    let roster = step.roster;
    let Some(cap) = &roster.units[j].defense.overheal else {
        return;
    };
    let state = &mut step.board.state[j];
    let mut room = cap.typical(&Live::default(), j) - state.shields.total();
    if health < max || room <= 0.0 {
        return;
    }
    let mut given = [0.0; MAX_SIDE];
    let own = past.at_most(room);
    given[roster.local(j)] = own;
    room -= own;
    let spare = state.mending.total();
    if spare > 0.0 {
        let part = room.at_most(spare) / spare;
        for (slot, heal) in given.iter_mut().zip(state.mending.by.iter_mut()) {
            *slot += *heal * part;
            *heal *= 1.0 - part;
        }
    }
    if given.iter().sum::<f64>() > 0.0 {
        state.shields.add(&given, HEAL_WAIT);
    }
}
