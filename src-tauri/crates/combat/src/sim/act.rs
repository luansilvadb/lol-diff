//! One fighter's step: cast, attack, then whatever its kit does with what just happened.

use super::events::Events;
use super::landed::Landed;
use super::ledger::Ledger;
use super::step::Step;
use super::{
    attacking, casting, channeling, counters, extras, gather, haunt, heals, late, periodic, procs, stacks,
    stored, triggers,
};

/// `events` is only lent, to be written over.
pub(crate) fn act<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) {
    events.clear();
    events.alone = std::mem::take(&mut step.board.memory[i].struck);
    channeling::end(step, i);
    periodic::ticking(step, i);
    late::run(step, i, events);
    gather::run(step, i);
    casting::cast(step, i, events);
    let replaced = periodic::channels(step, i, events);
    let replaced = replaced.max(extras::replaced(step, i, events));
    attacking::attack(step, i, events, replaced);
    extras::run(step, i, events);
    procs::run(step, i, events);
    counters::cycles(step, i, events);
    counters::marks(step, i, events);
    stored::run(step, i, events);
    counters::burns(step, i, events);
    heals::burning(step, i, events);
    stacks::grow(step, i, events);
    triggers::run(step, i, events);
    haunt::burst(step, i);
    step.swings[i] = events.swings;
    step.keys[i] = events.cast_count;
    if step.roster.guarded || step.roster.shares_hits {
        step.landed[i] = Landed::of(events);
    }
}
