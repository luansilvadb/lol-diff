//! What an earlier cast keeps doing: what was delivered over time and channels.

use super::blow::Blow;
use super::deliver::{gifts, strikes, Dose};
use super::dodge::dodge;
use super::events::Events;
use super::ledger::Ledger;
use super::release::dealt_by;
use super::smooth::covered;
use super::spread::spread;
use super::status::mark;
use super::step::Step;
use crate::outcome::Source;

/// Damage over time sticks to whom it landed on, wherever they go, and keeps going even while the
/// caster is stunned or dying.
pub(crate) fn ticking<L: Ledger>(step: &mut Step<L>, i: usize) {
    let roster = step.roster;
    for (c, cast) in roster.units[i].casts.iter().enumerate() {
        let (dt, aim) = (step.dt, step.aim[i]);
        let memory = &mut step.board.memory[i].casts[c];
        if cast.shot.is_some() {
            for (left, landed) in memory.hold.iter_mut().zip(&mut memory.holding) {
                *left = (*left - dt).max(0.0) + std::mem::take(landed);
            }
        }
        if cast.payload.over_seconds <= 0.0 {
            continue;
        }
        let mut dose = Dose {
            uses: memory.own.tick(dt),
            on: memory.foes.each_mut().map(|burning| burning.tick(dt)),
            dealt: 0.0,
        };
        // Nothing is left to burn on the dead.
        for (k, on) in dose.on.iter_mut().enumerate().take(aim.count) {
            if step.view[aim.first + k].health <= 0.0 {
                *on = 0.0;
            }
        }
        let by = cast.by;
        let before = dealt_by(step, i);
        strikes(step, i, &cast.payload.over, &dose.on, Blow::STAYS, by);
        dose.dealt = dealt_by(step, i) - before;
        gifts(step, i, &cast.payload.over, cast.pick, by, dose);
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
        let range = cast.range + step.view[i].range;
        // It keeps running with nobody left in reach, and lands less as the last one leaves.
        let open = step.aim[i].open(range);
        let shots = running * step.dt * channel.per_second.max(0.0) * step.view[i].free * open;
        let mut on = spread(&step.aim[i], range, cast.area);
        dodge(step, i, c, shots, &mut on);
        on.iter_mut().for_each(|hit| *hit *= shots);
        let (by, blow) = (cast.by, Blow::of(cast));
        let before = dealt_by(step, i);
        strikes(step, i, &cast.payload.now, &on, blow, by);
        let dealt = dealt_by(step, i) - before;
        let dose = Dose {
            uses: shots,
            on,
            dealt,
        };
        gifts(step, i, &cast.payload.now, cast.pick, by, dose);
        if channel.on_hit > 0.0 {
            let shared = on.map(|hit| hit * channel.on_hit);
            for (source, hit) in &unit.offense.on_hit {
                let by = Source::Effect(usize::from(*source));
                step.volley(i, std::slice::from_ref(hit), &shared, blow, by);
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
