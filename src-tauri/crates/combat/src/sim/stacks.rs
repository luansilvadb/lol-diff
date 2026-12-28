//! Stacks grow with attacks, hits, casts and time, and go together once nothing added to them for
//! as long as they last.

use super::events::Events;
use super::ledger::Ledger;
use super::smooth::ramp;
use super::step::Step;

/// Seconds around the end over which stacks about to go fade: a hair more attack speed keeps them
/// or loses them, and must not do it all at once.
const FADE: f64 = 0.5;

pub(crate) fn grow<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let dt = step.dt;
    let free = step.view[i].free * dt;
    let stacks = &step.roster.units[i].offense.stacks;
    for ((now, idle), stack) in step.board.memory[i].stacks.iter_mut().zip(stacks) {
        let swings = events.swings - if stack.of_first { events.second } else { 0.0 };
        let gain = stack.per_attack * swings
            + stack.per_hit * events.hitting
            + stack.per_cast * events.uses(stack.abilities)
            + stack.per_second * free;
        *now = (*now + gain).min(stack.max);
        if stack.seconds > 0.0 && *now > 0.0 {
            let most = (stack.per_attack.max(stack.per_hit))
                .max(stack.per_cast)
                .max(stack.per_second);
            *idle = waited(*idle, gain / most.max(1.0e-9), dt);
            let fade = FADE.min(0.5 * stack.seconds);
            let held = ramp(stack.seconds - *idle, -0.5 * fade, fade);
            // What was gained for as long as they last is there whatever became of the others.
            let latest = gain * stack.seconds / dt;
            *now = now.min((stack.max * held).max(latest));
        }
    }
}

/// Seconds since something last added, at the end of a step of `dt` in which something did `times`
/// times and began with `idle`. Each of them starts it over, and none is sure to be the last: it
/// tends to the time between two gains, which is what tells whether the stacks last, however the
/// steps cut it.
fn waited(idle: f64, times: f64, dt: f64) -> f64 {
    if times <= 0.0 {
        return idle + dt;
    }
    let apart = dt / times;
    apart + (idle - apart) * (-times).exp()
}
