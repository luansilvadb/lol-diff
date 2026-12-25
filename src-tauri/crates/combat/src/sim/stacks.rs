//! Stacks grow with attacks, casts and time, and never fall during a fight.

use super::events::Events;
use super::ledger::Ledger;
use super::step::Step;

pub(crate) fn grow<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let free = step.view[i].free * step.dt;
    let stacks = &step.roster.units[i].offense.stacks;
    for (now, stack) in step.board.memory[i].stacks.iter_mut().zip(stacks) {
        let gain = stack.per_attack * events.swings
            + stack.per_cast * events.cast_count
            + stack.per_second * free;
        *now = (*now + gain).min(stack.max);
    }
}
