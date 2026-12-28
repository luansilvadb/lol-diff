//! What waits for one recharge: a piece by itself, or several that share it. Each takes of it only
//! what it would work on, so one that does nothing where the others do leaves them all of it.

use super::at_line;
use super::constants::{MAX_CASTS, MAX_SIDE, MAX_TRIGGERED};
use super::each;
use super::events::Events;
use super::ledger::Ledger;
use super::seek;
use super::step::Step;
use super::trigger_events::{happened, of_target, on_target};
use super::triggers::{aimed, fire, let_through};
use crate::input::Event;
use crate::model::cast::Trigger;

/// Lets the recharge of slot `clock` come back, and goes off with what it has at hand.
pub(crate) fn share<L: Ledger>(step: &mut Step<L>, i: usize, clock: usize, events: &Events) {
    let roster = step.roster;
    let casts = &roster.units[i].casts;
    let cast = &casts[clock];
    if step.board.memory[i].casts[clock].each.is_some() {
        each::share(step, i, clock, events);
        return;
    }
    let regained = roster.regained(cast.recharge, cast.stored);
    // Time goes by once a step, however many times it is looked at.
    if step.heading.is_none() {
        let refill = &mut step.board.memory[i].casts[clock].refill;
        refill.pass(regained * step.dt);
    }
    let mut waiting = [(0, None, 0.0, 0.0); MAX_CASTS + MAX_TRIGGERED];
    let (mut count, mut wanted, mut mana) = (0, 0.0, 0.0);
    for (c, cast) in casts.iter().enumerate() {
        let Some(trigger) = cast
            .trigger
            .as_ref()
            .filter(|t| !t.uncapped && t.clock == clock && at_line::turn(step, t))
        else {
            continue;
        };
        let (times, landed) = happened(step, i, c, (cast, trigger), events);
        let uses = let_through(step, i, (cast, trigger), times, landed.is_some());
        if uses <= 0.0 {
            continue;
        }
        let worth = uses * passing(step, i, c, (trigger, events), landed);
        if worth > 0.0 {
            waiting[count] = (c, landed, uses, worth);
            count += 1;
            wanted += worth;
            mana += worth * cast.mana_cost;
        }
    }
    let refill = &mut step.board.memory[i].casts[clock].refill;
    let available = refill.at_hand();
    let cooldown = if wanted > 0.0 {
        (available / wanted).min(1.0)
    } else {
        1.0
    };
    let mana = if mana > 0.0 {
        (step.board.state[i].mana / mana).min(1.0)
    } else {
        1.0
    };
    // Whichever is shorter holds them back; the other then has enough for what is left.
    let share = cooldown.min(mana);
    refill.spend(wanted * share);
    for &(c, landed, uses, worth) in waiting.iter().take(count) {
        let Some(trigger) = casts[c].trigger.as_ref() else {
            continue;
        };
        let went_off = (uses * share, worth * share);
        fire(step, i, c, trigger, landed, went_off, events);
    }
}

/// How much of a use the conditions about the target let it make.
fn passing<L: Ledger>(
    step: &Step<L>,
    i: usize,
    c: usize,
    (trigger, events): (&Trigger, &Events),
    landed: Option<[f64; MAX_SIDE]>,
) -> f64 {
    // The hits that lead to an nth one were already held to its conditions.
    let asks = !matches!(trigger.event, Event::Nth { .. });
    if !asks || !trigger.when.iter().any(|when| of_target(*when)) {
        return 1.0;
    }
    let mut on = aimed(step, i, c, landed);
    let whole: f64 = on.iter().sum();
    // With nobody to ask about, what it does beside hitting still happens.
    if whole <= 0.0 {
        return 1.0;
    }
    on_target(step, i, (trigger, seek::found(trigger, events)), &mut on);
    // Over an area one of those it works on is enough for a whole use, whoever else it skips.
    (on.iter().sum::<f64>() / whole.min(1.0)).min(1.0)
}
