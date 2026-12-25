//! Effects with their own cooldown: after a cast, or on a counted event.

use super::blow::Blow;
use super::constants::MAX_SIDE;
use super::events::Events;
use super::ledger::Ledger;
use super::status::{apply, mark};
use super::step::Step;
use crate::outcome::Source;

pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (p, proc) in roster.units[i].offense.procs.iter().enumerate() {
        let (mut charge, mut pending) = step.board.memory[i].procs[p];
        charge = (charge + proc.recharge * step.dt).min(1.0);
        let by = Source::Effect(usize::from(proc.source));
        match proc.counted {
            // A cast loads it; the next attack carries it.
            None => {
                let loaded = events.cast_count.min(charge);
                charge -= loaded;
                pending = (pending + loaded).min(1.0);
                let fired = pending.min(events.swings);
                if fired > 0.0 {
                    pending -= fired;
                    let on = events.attacks.map(|count| count * fired / events.swings);
                    step.volley(i, &proc.hits, &on, Blow::ATTACK, by);
                    apply(step, i, &proc.crowd.controls, &proc.crowd.slows, &on, by);
                }
            }
            Some(counted) => {
                let landed: [f64; MAX_SIDE] = events.each(counted);
                let total: f64 = landed.iter().sum();
                let fired = charge.min(total);
                if fired > 0.0 {
                    charge -= fired;
                    let on = landed.map(|count| count * fired / total);
                    step.volley(i, &proc.hits, &on, Blow::AIMED, by);
                    mark(step, i, &on);
                }
            }
        }
        step.board.memory[i].procs[p] = (charge, pending);
    }
}
