//! Stacks grow with attacks, hits, casts and time, and go together once nothing added to them for
//! as long as they last.

use super::events::Events;
use super::ledger::Ledger;
use super::smooth::ramp;
use super::step::Step;

/// Seconds before the end over which stacks about to go fade: a hair more attack speed keeps them
/// or loses them, and must not do it all at once.
const FADE: f64 = 0.5;

pub(crate) fn grow<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let free = step.view[i].free * step.dt;
    let stacks = &step.roster.units[i].offense.stacks;
    for ((now, idle), stack) in step.board.memory[i].stacks.iter_mut().zip(stacks) {
        let gain = stack.per_attack * events.swings
            + stack.per_hit * events.hitting
            + stack.per_cast * events.cast_count
            + stack.per_second * free;
        *now = (*now + gain).min(stack.max);
        if stack.seconds > 0.0 {
            let most = (stack.per_attack.max(stack.per_hit))
                .max(stack.per_cast)
                .max(stack.per_second);
            let times = gain / most.max(1.0e-9);
            // On average, over the fights in which the step held one and those in which it did not.
            let none = 1.0 - times.min(1.0);
            *idle = (*idle + step.dt) * none + 0.5 * step.dt * (1.0 - none) / times.max(1.0);
            let held = ramp(stack.seconds - *idle, 0.0, FADE.min(0.5 * stack.seconds));
            // What was gained just now is there whatever became of the others.
            *now = now.min((stack.max * held).max(gain.min(stack.max)));
        }
    }
}
