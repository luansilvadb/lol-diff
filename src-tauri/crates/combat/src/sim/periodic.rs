//! What an earlier cast keeps doing: what was delivered over time and channels.

use super::blow::{kept, Blow};
use super::deliver::{gifts, strikes, Dose};
use super::dodge::{dodge, missed};
use super::events::Events;
use super::gray;
use super::harm::{hold, sent};
use super::ledger::Ledger;
use super::memory::Burning;
use super::on_hit;
use super::release::drained;
use super::smooth::covered;
use super::spread::spread;
use super::status::mark;
use super::step::Step;
use super::wall;

/// Damage over time sticks to whom it landed on, wherever they go, and keeps going even while the
/// caster is stunned or dying.
pub(crate) fn ticking<L: Ledger>(step: &mut Step<L>, i: usize) {
    let unit = &step.roster.units[i];
    for c in unit.lingering.ticking.each() {
        let cast = &unit.casts[c];
        let (dt, aim, out) = (step.dt, &step.aim[i], step.view[i].out);
        let memory = &mut step.board.memory[i].casts[c];
        if cast.shot.is_some() {
            for (left, landed) in memory.hold.iter_mut().zip(&mut memory.holding) {
                *left = (*left - dt).max(0.0) + std::mem::take(landed);
            }
        }
        let burning = |left: &Burning| left.uses > 0.0;
        if !burning(&memory.own) && !memory.foes.iter().any(burning) {
            continue;
        }
        let mut dose = Dose {
            uses: memory.own.tick(dt) / out,
            on: memory.foes.each_mut().map(|burning| burning.tick(dt) / out),
            dealt: 0.0,
            found: 1.0 - memory.missed,
        };
        // Nothing is left to burn on the dead.
        for (k, on) in dose.on.iter_mut().enumerate().take(aim.count) {
            if step.view[aim.first + k].health <= 0.0 {
                *on = 0.0;
            }
        }
        step.caught(i, &mut dose.on);
        let by = cast.by;
        let held = cast.shared.map(|shared| (shared, sent(step, i)));
        let before = drained(step, i, cast);
        let over = Blow::STAYS.stealing(cast.life_steal);
        strikes(step, i, &cast.payload.over, &dose.on, over, by);
        dose.dealt = drained(step, i, cast) - before;
        if let Some((shared, before)) = &held {
            hold(step, i, *shared, before, &dose.on);
        }
        let owed = step.inbox[i].cost;
        gifts(step, i, &cast.payload.over, cast.pick, by, dose);
        gray::charged(step, i, c, owed);
    }
}

/// Returns the share of the step in which a channel takes the place of basic attacks.
pub(crate) fn channels<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) -> f64 {
    let roster = step.roster;
    let unit = &roster.units[i];
    let mut replaced: f64 = 0.0;
    for c in unit.lingering.channels.each() {
        let cast = &unit.casts[c];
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
        let mut on = spread(&step.aim[i], range, cast.area, cast.crowd(roster.crowd));
        let aimed: f64 = on.iter().sum();
        dodge(step, i, c, shots, &mut on);
        wall::stop(step, i, cast, &mut on);
        missed(step, (i, c), aimed, &on);
        on.iter_mut().for_each(|hit| *hit *= shots);
        let kept = kept(cast, &step.aim[i], cast.crowd(roster.crowd));
        let blow = Blow::of(&kept).stealing(cast.life_steal);
        let by = cast.by;
        let held = cast.shared.map(|shared| (shared, sent(step, i)));
        let before = drained(step, i, cast);
        strikes(step, i, &cast.payload.now, &on, blow, by);
        let dealt = drained(step, i, cast) - before;
        if let Some((shared, before)) = &held {
            hold(step, i, *shared, before, &on);
        }
        let dose = Dose {
            uses: shots,
            on,
            dealt,
            found: 1.0 - step.board.memory[i].casts[c].missed,
        };
        gifts(step, i, &cast.payload.now, cast.pick, by, dose);
        if channel.on_hit > 0.0 {
            let hits = on_hit::apply(step, i, &on, channel.on_hit, blow);
            // Only the keys have a place in `casts`.
            if cast.trigger.is_none() {
                events.cast(c, channel.on_hit, (&on, shots));
            }
            on_hit::note(step, (i, c), Some(&mut *events), hits, (&on, shots));
        }
        mark(step, i, &on);
        if channel.replaces_attacks {
            replaced = replaced.max(running);
        }
    }
    replaced
}
