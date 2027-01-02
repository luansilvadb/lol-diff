//! Basic attacks that carry what an earlier cast put on them.

use super::blow::Blow;
use super::deliver::{gifts, strikes, Dose};
use super::events::Events;
use super::harm::{hold, sent};
use super::ledger::Ledger;
use super::release::drained;
use super::smooth::covered;
use super::step::Step;
use crate::model::cast::Cast;
use crate::model::payload::Bundle;

/// Attacks an earlier cast left loaded, and those it keeps enhancing for a while.
pub(crate) fn empowered<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let unit = &step.roster.units[i];
    for c in unit.lingering.attacks.each() {
        let cast = &unit.casts[c];
        let payload = &cast.payload;
        if payload.next.has.anything {
            let waiting = &mut step.board.memory[i].casts[c].empowered;
            let used = waiting.min(events.swings);
            if used > 0.0 {
                *waiting -= used;
                carry(step, i, (&payload.next, cast), events, used);
            }
        }
        if payload.lasting.has.anything {
            let dt = step.dt;
            let left = &mut step.board.memory[i].casts[c].lasting;
            let standing = covered(*left, dt);
            *left = (*left - dt).max(0.0);
            let used = events.swings * standing;
            if used > 0.0 {
                carry(step, i, (&payload.lasting, cast), events, used);
            }
        }
    }
}

/// `used` of the step's attacks carry `bundle`.
fn carry<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    (bundle, cast): (&Bundle, &Cast),
    events: &Events,
    used: f64,
) {
    let on = events.attacks.map(|count| count * used / events.swings);
    let by = cast.by;
    let held = cast.shared.map(|shared| (shared, sent(step, i)));
    let before = drained(step, i, cast);
    strikes(step, i, bundle, &on, Blow::ATTACK, by);
    let dealt = drained(step, i, cast) - before;
    if let Some((shared, before)) = &held {
        hold(step, i, *shared, before, &on);
    }
    let dose = Dose {
        uses: used,
        on,
        dealt,
        found: 1.0,
    };
    gifts(step, i, bundle, cast.pick, by, dose);
}
