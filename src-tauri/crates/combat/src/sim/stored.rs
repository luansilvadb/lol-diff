//! Stacks left on a target, which hurt while they last and all go off with one cast.

use super::blow::Blow;
use super::constants::MAX_SIDE;
use super::events::Events;
use super::further::further;
use super::heals;
use super::ledger::Ledger;
use super::smooth::completed;
use super::step::Step;
use crate::outcome::Source;

/// Stacks worth waiting for before spending them.
const WORTH_SPENDING: f64 = 4.0;

/// How ready ability `c` of `i` is to be cast: an ability that spends stacks waits for them.
pub(crate) fn ready<L: Ledger>(step: &Step<L>, i: usize, c: usize) -> f64 {
    let offense = &step.roster.units[i].offense;
    let mut ready = 1.0;
    for (stored, on) in offense.stored.iter().zip(&step.board.memory[i].stored) {
        if stored.release != Some(c as u8) {
            continue;
        }
        let hold = stored.max.min(WORTH_SPENDING);
        let shares = step.aim[i].share.iter().zip(on);
        ready *= shares
            .map(|(share, stacks)| share * (stacks / hold).min(1.0))
            .sum::<f64>();
    }
    ready
}

pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (s, stored) in roster.units[i].offense.stored.iter().enumerate() {
        let offense = &roster.units[i].offense;
        let mut landed = events.counting(stored.counted, &offense.times);
        further(
            offense,
            events,
            stored.counted,
            &offense.times,
            &mut landed,
        );
        let released = stored
            .release
            .and_then(|c| events.casts.get(usize::from(c)));
        let (mut first, mut each, mut held) = ([0.0; MAX_SIDE], [0.0; MAX_SIDE], [0.0; MAX_SIDE]);
        let on = &mut step.board.memory[i].stored[s];
        for k in 0..MAX_SIDE {
            // With no key to spend them, stacks that deal something on the way out go off by
            // themselves each time they reach their most.
            if stored.bursts {
                let count = on[k] + landed[k];
                let done = completed(count, stored.max) - completed(on[k], stored.max);
                first[k] = done;
                each[k] = done * (stored.max - 1.0);
                on[k] = count;
                // Held while the first load builds, then half of it on average.
                let gone = completed(count, stored.max).min(1.0) * (stored.max - 1.0) / 2.0;
                held[k] = (count.min(stored.max - 1.0) - gone).max(0.0) * step.dt;
                continue;
            }
            let mut stacks = (on[k] + landed[k]).min(stored.max);
            if let Some(released) = released {
                let spent = released[k].min(1.0);
                first[k] = spent * stacks.min(1.0);
                each[k] = spent * (stacks - 1.0).max(0.0);
                stacks -= spent * stacks;
            }
            on[k] = stacks;
            held[k] = stacks * step.dt;
        }
        step.caught(i, &mut held);
        let by = Source::Effect(usize::from(stored.source));
        step.volley(i, &stored.first, &first, Blow::AIMED, by);
        step.volley(i, &stored.each, &each, Blow::AIMED, by);
        step.volley(i, &stored.while_held, &held, Blow::STAYS, by);
        heals::stacks(step, i, &stored.while_held, &held);
    }
}
