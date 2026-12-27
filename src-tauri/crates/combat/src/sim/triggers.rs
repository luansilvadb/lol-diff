//! What goes off on an event instead of a key: item and rune procs. Each one counts how much of
//! its event the step held, lets as much of it through as its cooldown allows, and delivers its
//! payload like any cast.

use super::attacking::{held_up, rate};
use super::coef::holds;
use super::constants::{MAX_CASTS, MAX_SIDE, MAX_TRIGGERED};
use super::deliver::reach;
use super::dodge::dodge;
use super::events::Events;
use super::ledger::Ledger;
use super::release::deliver;
use super::seek;
use super::spread::spread;
use super::step::Step;
use super::trigger_events::{happened, of_target, on_target, seen_by};
use crate::input::{Condition, Event};
use crate::model::cast::{Cast, Trigger};
use crate::model::payload::Reach;

pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    if step.board.state[i].health <= 0.0 {
        return;
    }
    let casts = &step.roster.units[i].casts;
    for (c, cast) in casts.iter().enumerate() {
        let Some(trigger) = &cast.trigger else {
            continue;
        };
        if trigger.uncapped {
            let (count, landed) = happened(step, i, c, (cast, trigger), events);
            let uses = let_through(step, i, (cast, trigger), count, landed.is_some());
            fire(step, i, c, trigger, landed, uses, events);
        } else if trigger.clock == c {
            share_cooldown(step, i, c, events);
        }
    }
}

fn share_cooldown<L: Ledger>(step: &mut Step<L>, i: usize, clock: usize, events: &Events) {
    let roster = step.roster;
    let casts = &roster.units[i].casts;
    let cast = &casts[clock];
    let regained = roster.regained(cast.recharge, cast.stored);
    step.board.memory[i].casts[clock]
        .refill
        .pass(regained * step.dt);
    let mut waiting = [(0, None, 0.0); MAX_CASTS + MAX_TRIGGERED];
    let (mut count, mut wanted, mut mana) = (0, 0.0, 0.0);
    for (c, cast) in casts.iter().enumerate() {
        let Some(trigger) = cast
            .trigger
            .as_ref()
            .filter(|t| !t.uncapped && t.clock == clock)
        else {
            continue;
        };
        let (times, landed) = happened(step, i, c, (cast, trigger), events);
        let uses = let_through(step, i, (cast, trigger), times, landed.is_some());
        if uses > 0.0 {
            waiting[count] = (c, landed, uses);
            count += 1;
            wanted += uses;
            mana += uses * cast.mana_cost;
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
    let share = cooldown * mana;
    refill.spend(wanted * share);
    for &(c, landed, uses) in waiting.iter().take(count) {
        let cast = &casts[c];
        let Some(trigger) = cast.trigger.as_ref() else {
            continue;
        };
        fire(step, i, c, trigger, landed, uses * share, events);
    }
}

fn fire<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    trigger: &Trigger,
    landed: Option<[f64; MAX_SIDE]>,
    uses: f64,
    events: &Events,
) {
    if uses <= 0.0 {
        return;
    }
    let on = on_enemies(step, i, c, (landed, seek::found(trigger, events)), uses);
    let cast = &step.roster.units[i].casts[c];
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
    state.busy += uses * held;
    if cast.resets_attack {
        state.extra_swings += uses;
    }
    deliver(step, (i, c), uses, on, None);
}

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
    if cast.mana_cost > 0.0 {
        uses = uses.min(state.mana / cast.mana_cost);
    }
    uses
}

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
