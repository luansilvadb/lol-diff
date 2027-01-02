//! What goes off on an event instead of a key: item and rune procs. Each one counts how much of
//! its event the step held, lets as much of it through as its cooldown allows, and delivers its
//! payload like any cast.

use super::at_line;
use super::attacking::{held_up, rate};
use super::constants::MAX_SIDE;
use super::deliver::reach;
use super::dodge::{dodge, missed};
use super::events::Events;
use super::ledger::Ledger;
use super::raise::holds_of;
use super::recharge;
use super::release::deliver;
use super::seek;
use super::spread::spread;
use super::step::Step;
use super::trigger_events::{happened, of_target, on_target, seen_by};
use crate::input::{Condition, Event};
use crate::model::cast::{Cast, Trigger};
use crate::model::payload::Reach;
use crate::outcome::Source;

pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    if step.board.state[i].health <= 0.0 {
        return;
    }
    let casts = &step.roster.units[i].casts;
    for (c, cast) in casts.iter().enumerate() {
        let Some(trigger) = &cast.trigger else {
            continue;
        };
        if trigger.uncapped && at_line::turn(step, trigger) {
            let (count, landed) = happened(step, i, c, (cast, trigger), events);
            let uses = let_through(step, i, (cast, trigger), count, landed.is_some());
            fire(step, i, c, trigger, landed, (uses, uses), events);
        } else if !trigger.uncapped && trigger.clock == c {
            recharge::share(step, i, c, events);
        }
    }
}

/// `uses` of it go out to the enemies; of those, the ones that `went_off` are what is paid for.
pub(crate) fn fire<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    trigger: &Trigger,
    landed: Option<[f64; MAX_SIDE]>,
    (uses, went_off): (f64, f64),
    events: &Events,
) {
    if went_off <= 0.0 {
        return;
    }
    let on = on_enemies(step, i, c, (landed, seek::found(trigger, events)), uses);
    let cast = &step.roster.units[i].casts[c];
    let gauge = &mut step.board.memory[i].casts[c].gauge;
    match trigger.event {
        Event::Energized { .. } => *gauge -= 100.0 * went_off,
        Event::Start => *gauge += went_off,
        _ => {}
    }
    let held = if cast.cast_time > 0.0 {
        held_up(cast.cast_time, rate(step, i))
    } else {
        0.0
    };
    let state = &mut step.board.state[i];
    state.mana = (state.mana - went_off * cast.mana_cost).max(0.0);
    // Its cast time and attack reset are paid and earned in the next step's attacking.
    state.busy += went_off * held;
    if cast.resets_attack {
        state.extra_swings += went_off;
    }
    deliver(step, (i, c), went_off, on, None);
}

/// How many of the `count` times its event happened it goes off: as many as its conditions and the
/// mana allow. The recharge is shared out afterwards.
pub(crate) fn let_through<L: Ledger>(
    step: &Step<L>,
    i: usize,
    (cast, trigger): (&Cast, &Trigger),
    count: f64,
    landed: bool,
) -> f64 {
    let state = &step.board.state[i];
    // What goes off on its own needs its holder up.
    let mut gate = own_gate(step, i, (trigger, cast.by)) * state.up;
    // What is aimed at enemies with none of them in reach is kept, not thrown away.
    if cast.payload.lands && !landed {
        gate *= step.aim[i].open(cast.range + step.view[i].range);
    }
    let mut uses = count * gate;
    if cast.mana_cost > 0.0 {
        uses = uses.min(state.mana / cast.mana_cost);
    }
    uses
}

/// The part of the conditions that does not depend on whom it lands on.
fn own_gate<L: Ledger>(step: &Step<L>, i: usize, (trigger, by): (&Trigger, Source)) -> f64 {
    let source = match by {
        Source::Effect(at) => at,
        _ => usize::MAX,
    };
    let targeted = |when: &&Condition| !of_target(**when);
    let mut gate = 1.0;
    if trigger.when.is_empty() {
        return gate;
    }
    if let Some(j) = step.roster.foes(i).next() {
        let seen = seen_by(step, i, j, 0);
        for when in trigger.when.iter().filter(targeted) {
            gate *= holds_of(*when, source, &seen);
        }
    }
    gate
}

/// Whom one use lands on: where the event landed, or else by reach.
pub(crate) fn aimed<L: Ledger>(
    step: &Step<L>,
    i: usize,
    c: usize,
    landed: Option<[f64; MAX_SIDE]>,
) -> [f64; MAX_SIDE] {
    let cast = &step.roster.units[i].casts[c];
    match landed {
        Some(landed) if landed.iter().sum::<f64>() > 0.0 => {
            let total: f64 = landed.iter().sum();
            landed.map(|hit| hit / total)
        }
        _ => spread(
            &step.aim[i],
            cast.range + step.view[i].range,
            cast.area,
            cast.crowd(step.roster.crowd),
        ),
    }
}

/// Whom it lands on, as many times over as it is used, and what the target conditions leave.
fn on_enemies<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    (landed, bearing): (Option<[f64; MAX_SIDE]>, Option<[f64; MAX_SIDE]>),
    uses: f64,
) -> [f64; MAX_SIDE] {
    let mut on = aimed(step, i, c, landed);
    let cast = &step.roster.units[i].casts[c];
    let before: f64 = on.iter().sum();
    dodge(step, i, c, uses, &mut on);
    missed(step, (i, c), before, &on);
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
