//! What an earlier cast keeps doing: damage over time and channels.

use super::events::Events;
use super::ledger::Ledger;
use super::smooth::covered;
use super::spread::spread;
use super::status::mark;
use super::step::Step;
use crate::outcome::Source;

/// Far enough to reach anyone: what is already on a target does not care about range.
const ANYWHERE: f64 = 1.0e6;

/// Burns of abilities keep going even while the caster is stunned or dying.
pub(crate) fn ticking<L: Ledger>(step: &mut Step<L>, i: usize) {
    let roster = step.roster;
    for (c, cast) in roster.units[i].casts.iter().enumerate() {
        let memory = &mut step.board.memory[i].casts[c];
        if memory.burning <= 0.0 {
            continue;
        }
        let part = memory.burning * (step.dt / memory.burn_left).min(1.0);
        memory.burning -= part;
        memory.burn_left = (memory.burn_left - step.dt).max(0.0);
        let mut on = spread(&step.aim[i], ANYWHERE, cast.area);
        on.iter_mut().for_each(|hit| *hit *= part);
        let by = Source::Ability(usize::from(cast.source));
        step.volley(i, &cast.over_time, &on, false, by);
    }
}

/// Returns the share of the step in which a channel takes the place of basic attacks.
pub(crate) fn channels<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) -> f64 {
    let roster = step.roster;
    let unit = &roster.units[i];
    let mut replaced: f64 = 0.0;
    for (c, cast) in unit.casts.iter().enumerate() {
        let Some(channel) = cast.channel else {
            continue;
        };
        let memory = &mut step.board.memory[i].casts[c];
        if memory.channel <= 0.0 {
            continue;
        }
        let running = covered(memory.channel, step.dt);
        memory.channel = (memory.channel - step.dt).max(0.0);
        let shots = running * step.dt * channel.per_second.max(0.0) * step.view[i].free;
        let range = cast.range + step.view[i].range;
        let mut on = spread(&step.aim[i], range, cast.area);
        on.iter_mut().for_each(|hit| *hit *= shots);
        let by = Source::Ability(usize::from(cast.source));
        step.volley(i, &cast.strikes, &on, false, by);
        if channel.on_hit > 0.0 {
            let shared = on.map(|hit| hit * channel.on_hit);
            for (source, hit) in &unit.offense.on_hit {
                let by = Source::Effect(usize::from(*source));
                step.volley(i, std::slice::from_ref(hit), &shared, false, by);
            }
            for (events, hit) in events.casts[c].iter_mut().zip(shared) {
                *events += hit;
            }
        }
        mark(step, i, &on);
        if channel.replaces_attacks {
            replaced = replaced.max(running);
        }
    }
    replaced
}
