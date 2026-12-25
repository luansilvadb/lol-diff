//! One fighter's step: cast, attack, then whatever its kit does with what just happened.

use super::events::Events;
use super::ledger::Ledger;
use super::step::Step;
use super::{attacking, casting, counters, extras, periodic, procs, stacks, stored, triggers};

pub(crate) fn act<L: Ledger>(step: &mut Step<L>, i: usize) {
    let mut events = Events::default();
    periodic::ticking(step, i);
    casting::cast(step, i, &mut events);
    let replaced = periodic::channels(step, i, &mut events);
    let replaced = replaced.max(extras::replaced(step, i));
    attacking::attack(step, i, &mut events, replaced);
    extras::run(step, i, &events);
    procs::run(step, i, &events);
    counters::cycles(step, i, &events);
    counters::marks(step, i, &events);
    stored::run(step, i, &events);
    counters::burns(step, i, &events);
    stacks::grow(step, i, &events);
    triggers::run(step, i, &events);
}
