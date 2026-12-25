//! Healing against the step's damage. Regeneration and life steal flow as the damage does; heals
//! wait in reserve until health is missing.

use super::constants::{HEAL_WAIT, MAX_SIDE};
use super::inbox::Inbox;
use super::ledger::{Deed, Ledger};
use super::smooth::{covered, ramp};
use super::step::Step;
use super::tally::Tally;
use crate::outcome::Source;
use crate::rules::sustain::wounded;

/// `through` is the damage past the shields; `reached` gets the health at the end of the step.
pub(crate) fn mend<L: Ledger>(
    step: &mut Step<L>,
    j: usize,
    inbox: &Inbox,
    through: f64,
    tally: &mut Tally,
    reached: &mut f64,
) {
    let roster = step.roster;
    let max = roster.units[j].stats.health;
    let team = roster.team(roster.side(j));
    let dt = step.dt;
    let state = &mut step.board.state[j];
    // The dead are not healed back.
    let living = ramp(state.health / max, 0.0, 0.01);
    let kept = wounded(covered(state.wounded_left, dt)) * living;
    let own = roster.units[j].stats.health_per_5 / 5.0 * dt + tally.leech[j];
    if L::ACTIVE {
        step.ledger.add(j, Source::Sustain, Deed::Aid, own);
    }
    // Netted against the step's damage: both flow during the same seconds.
    let hurt = state.health - through;
    let healed = (hurt + own * kept).min(max);
    if own > 0.0 && kept > 0.0 {
        tally.prevented[j] += (healed - hurt).max(0.0);
    }

    state.mending.add(&inbox.heal, HEAL_WAIT);
    let mut drawn = [0.0; MAX_SIDE];
    let wanted = (max - healed).max(0.0) / kept.max(1.0e-9);
    let from_reserve = state.mending.absorb(wanted, &mut drawn);
    state.mending.fade(dt);
    for (slot, part) in drawn.iter().take(team.len()).enumerate() {
        tally.prevented[team.start + slot] += part * kept;
    }
    *reached = healed + from_reserve * kept;
}
