//! What waits for a health line goes off once all have acted and before any damage lands: the blow
//! that takes health under the line meets what it does, as it meets a lifeline's shield.

use super::events::Events;
use super::inbox::Grant;
use super::ledger::Ledger;
use super::shared::hand_out;
use super::step::Step;
use super::triggers;
use crate::input::{BoostStat, Event};
use crate::model::cast::Trigger;
use crate::model::modifier::ModStat;

fn waits(trigger: &Trigger) -> bool {
    matches!(trigger.event, Event::HealthBelow(_))
}

/// Whether the trigger is looked at in this pass of the step.
pub(crate) fn turn<L: Ledger>(step: &Step<L>, trigger: &Trigger) -> bool {
    waits(trigger) == step.heading.is_some()
}

pub(crate) fn run<L: Ledger>(step: &mut Step<L>, events: &mut Events) {
    events.clear();
    let roster = step.roster;
    for (i, unit) in roster.units.iter().enumerate() {
        if !unit.casts.iter().any(|cast| cast.trigger.as_ref().is_some_and(waits)) {
            continue;
        }
        step.heading = Some(heading(step, i));
        let granted = step.grants.len();
        triggers::run(step, i, events);
        grow(step, i, granted);
    }
    step.heading = None;
    hand_out(step);
}

/// The health the step's damage is about to leave it with, past the barriers and shields it has.
fn heading<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let (state, inbox) = (&step.board.state[i], &step.inbox[i]);
    let incoming: f64 = inbox.damage.iter().sum();
    let wards = state.magic_barrier + state.wards.total() + inbox.ward.by.total();
    let shields = state.barrier + state.shields.total() + inbox.shield.by.total();
    let covered = wards.min(inbox.magic) + shields;
    state.health - (incoming - covered).max(0.0)
}

/// Health granted to it just now, since `from` on the list, stands against that very blow. All else
/// that is granted waits for the next step, as ever.
fn grow<L: Ledger>(step: &mut Step<L>, i: usize, from: usize) {
    let health = ModStat::Stat(BoostStat::Health);
    let (mods, held) = (&step.roster.mods, &step.board.mods);
    let gained: f64 = step.grants[from..]
        .iter()
        .filter_map(|grant| match *grant {
            Grant::Mod { to, id, size, times } if to == i && mods[usize::from(id)].stat == health => {
                Some(held.filled((to, usize::from(id)), (size, times)))
            }
            _ => None,
        })
        .sum();
    let state = &mut step.board.state[i];
    state.health += gained.max(0.0) * state.up;
    state.extra += gained.max(0.0);
}
