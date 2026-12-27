//! What goes off on an event instead of a key: item and rune procs. Each one counts how much of
//! its event the step held, lets as much of it through as its cooldown allows, and delivers its
//! payload like any cast.

use super::attacking::{held_up, rate};
use super::coef::{holds, seen, Seen};
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::deliver::reach;
use super::dodge::dodge;
use super::events::Events;
use super::ledger::Ledger;
use super::release::deliver;
use super::seek;
use super::spread::spread;
use super::step::Step;
use super::trigger_events::happened;
use crate::input::{Condition, Event};
use crate::model::cast::{Cast, Trigger};
use crate::model::payload::Reach;

pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    let casts = &roster.units[i].casts;
    if step.board.state[i].health <= 0.0 {
        return;
    }
    for (c, cast) in casts.iter().enumerate() {
        let Some(trigger) = &cast.trigger else {
            continue;
        };
        if !trigger.uncapped && trigger.clock == c {
            let regained = roster.regained(cast.recharge, cast.stored);
            let refill = &mut step.board.memory[i].casts[c].refill;
            refill.pass(regained * step.dt);
        }
        let (count, landed) = happened(step, i, c, (cast, trigger), events);
        let uses = let_through(step, i, (cast, trigger), count, landed.is_some());
        if uses <= 0.0 {
            continue;
        }
        let on = on_enemies(step, i, c, (landed, seek::found(trigger, events)), uses);
        if !trigger.uncapped {
            let waiting = &mut step.board.memory[i].casts[trigger.clock];
            waiting.refill.spend(uses);
        }
        let gauge = &mut step.board.memory[i].casts[c].gauge;
        match trigger.event {
            Event::Energized { .. } => *gauge -= 100.0 * uses,
            Event::Start => *gauge += uses,
            _ => {}
        }
        let held = if cast.cast_time > 0.0 {
            held_up(cast.cast_time, rate(step, i))
        } else {
            0.0
        };
        let state = &mut step.board.state[i];
        state.mana = (state.mana - uses * cast.mana_cost).max(0.0);
        // Its cast time and attack reset are paid and earned in the next step's attacking.
        state.busy += uses * held;
        if cast.resets_attack {
            state.extra_swings += uses;
        }
        deliver(step, (i, c), uses, on, None);
    }
}

/// How many of the `count` times its event happened it goes off: as many as its conditions, its
/// cooldown and the mana allow.
fn let_through<L: Ledger>(
    step: &Step<L>,
    i: usize,
    (cast, trigger): (&Cast, &Trigger),
    count: f64,
    landed: bool,
) -> f64 {
    let state = &step.board.state[i];
    // What goes off on its own needs its holder up.
    let mut gate = own_gate(step, i, trigger) * state.up;
    // What is aimed at enemies with none of them in reach is kept, not thrown away.
    if cast.payload.lands && !landed {
        gate *= step.aim[i].open(cast.range + step.view[i].range);
    }
    let mut uses = count * gate;
    if !trigger.uncapped {
        uses = uses.min(step.board.memory[i].casts[trigger.clock].refill.at_hand());
    }
    if cast.mana_cost > 0.0 {
        uses = uses.min(state.mana / cast.mana_cost);
    }
    uses
}

/// The part of the conditions that does not depend on whom it lands on.
fn own_gate<L: Ledger>(step: &Step<L>, i: usize, trigger: &Trigger) -> f64 {
    let targeted = |when: &&Condition| !of_target(**when);
    let mut gate = 1.0;
    if trigger.when.is_empty() {
        return gate;
    }
    if let Some(j) = step.roster.foes(i).next() {
        let seen = seen_by(step, i, j, 0);
        for when in trigger.when.iter().filter(targeted) {
            gate *= holds(*when, &seen);
        }
    }
    gate
}

/// Whom it lands on: where the event landed, or by reach; then what the target conditions leave.
fn on_enemies<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    (landed, bearing): (Option<[f64; MAX_SIDE]>, Option<[f64; MAX_SIDE]>),
    uses: f64,
) -> [f64; MAX_SIDE] {
    let aim = &step.aim[i];
    let cast = &step.roster.units[i].casts[c];
    let mut on = match landed {
        Some(landed) if landed.iter().sum::<f64>() > 0.0 => {
            let total: f64 = landed.iter().sum();
            landed.map(|hit| hit / total)
        }
        _ => spread(
            aim,
            cast.range + step.view[i].range,
            cast.area,
            cast.crowd(step.roster.crowd),
        ),
    };
    dodge(step, i, c, uses, &mut on);
    on.iter_mut().for_each(|hit| *hit *= uses);
    if cast.beside > 0.0 {
        on = reach(step, i, Reach::Splash(cast.beside), &on);
    }
    match &cast.trigger {
        // The hits that led to it were already held to its conditions.
        Some(trigger) if !matches!(trigger.event, Event::Nth { .. }) => {
            on_target(step, i, (trigger, bearing), &mut on);
        }
        _ => {}
    }
    on
}

/// Leaves of what lands on each enemy what the conditions about that enemy let through; `bearing` is
/// known when whom it landed on was chosen for the tag it asks for.
pub(crate) fn on_target<L: Ledger>(
    step: &Step<L>,
    i: usize,
    (trigger, bearing): (&Trigger, Option<[f64; MAX_SIDE]>),
    on: &mut [f64; MAX_SIDE],
) {
    let aim = &step.aim[i];
    let when = trigger.when.iter().filter(|when| of_target(**when));
    for (k, hit) in on.iter_mut().enumerate().take(aim.count) {
        if *hit <= 0.0 {
            continue;
        }
        for when in when.clone() {
            *hit *= match (when, bearing) {
                (Condition::Tagged { .. }, Some(bearing)) => bearing[k],
                _ => holds(*when, &seen_by(step, i, aim.first + k, k)),
            };
        }
    }
}

fn seen_by<'s, L: Ledger>(step: &'s Step<L>, i: usize, j: usize, k: usize) -> Seen<'s> {
    let views: &[_; MAX_UNITS] = step.view;
    let distance = step.aim[i].distance[k];
    seen(step.roster, step.board, views, (i, j), distance, step.dt)
}

/// Whether a condition reads whom something lands on.
fn of_target(when: Condition) -> bool {
    matches!(
        when,
        Condition::TargetBelow(_)
            | Condition::TargetAbove(_)
            | Condition::FartherThan(_)
            | Condition::CloserThan(_)
            | Condition::TargetImpaired
            | Condition::TargetAlone(_)
            | Condition::Tagged { .. }
    )
}
