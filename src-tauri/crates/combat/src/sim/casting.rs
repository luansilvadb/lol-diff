//! Abilities as tanks: each pours out while the fighter can use it, and what poured out is back a
//! cooldown later. A use comes out over a short window, so a hair more haste or health never moves
//! a whole burst from one side of a death to the other.

use super::constants::{MAX_CASTS, WINDOW};
use super::events::Events;
use super::ledger::Ledger;
use super::release::release;
use super::smooth::{covered, Bounds};
use super::step::Step;
use super::{channeling, haunt, stored, waits};
use crate::input::ControlKind;
use crate::model::cast::Waits;
use crate::rules::pace::MAX_HASTE;

pub(crate) fn cast<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) {
    let roster = step.roster;
    let (casts, keyed) = (&roster.units[i].casts, roster.units[i].keyed);
    if keyed == 0 {
        return;
    }
    let (view, dt) = (&step.view[i], step.dt);
    let state = &step.board.state[i];
    let able = view.free * view.casting * (1.0 - covered(state.held(ControlKind::Silence), dt));
    let grounded = covered(state.held(ControlKind::Ground), dt);
    let haste = roster.units[i].stats.ability_haste.clamp(0.0, MAX_HASTE);
    let raised = (haste + view.bonus.ability_haste.at_least(0.0)).at_most(MAX_HASTE);
    let quicker = (100.0 + raised) / (100.0 + haste);

    let stats = &roster.units[i].stats;
    let state = &mut step.board.state[i];
    let full = stats.mana.at_least(state.mana);
    state.mana = (state.mana + stats.mana_per_5 / 5.0 * dt * roster.stretch).at_most(full);
    // What is left of long casts begun before.
    let time_left = (dt * view.free - state.casting.tick(dt)).at_least(0.0);

    let mut wants = [0.0; MAX_CASTS];
    let (mut seconds, mut mana) = (0.0, 0.0);
    let attack_speed = stats.bonus_attack_speed + view.bonus.attack_speed;
    for (c, (want, cast)) in wants.iter_mut().zip(casts).enumerate().take(keyed) {
        let memory = &mut step.board.memory[i].casts[c];
        let tempo = cast.tempo.map_or(1.0, |(per_bonus, at_most)| {
            1.0 / (1.0 - (per_bonus * attack_speed).clamp(0.0, at_most))
        });
        let pace = cast.recharge * quicker * tempo;
        memory.refill.pass(roster.regained(pace, cast.stored) * dt);
        memory.used = 0.0;
        memory.tab.pass(cast, dt * roster.stretch);
        if let Some(turn) = &mut memory.turn {
            turn.pass(roster.regained(1.0 / cast.wait, 1.0) * dt);
        }
        let willing = memory.tab.willing(cast);
        let gate = waits::met(step, i, cast) * stored::ready(step, i, c) * willing;
        let memory = &step.board.memory[i].casts[c];
        // The gate limits the flow, not the amount stored, or the step length would change how
        // fast a half-open gate drains the tank.
        // A dash cannot be used rooted to the ground, and a cleanse works while controlled.
        let usable = match cast.waits {
            Waits::Controlled => 1.0,
            _ if cast.dash > 0.0 => able * (1.0 - grounded),
            _ => able,
        };
        let turn = memory.turn.as_ref().map_or(f64::INFINITY, |t| t.at_hand());
        let ready = memory.refill.at_hand().at_most(turn);
        *want = ready.at_most(gate * usable * dt * memory.pace) * cast.worth;
        seconds += *want * cast.cast_time.at_most(WINDOW);
        mana += memory.tab.owed(cast, *want);
    }
    // Neither the time of the step nor the mana can be overspent. Time shrinks everything
    // together; missing mana only what costs some.
    let free = haunt::free(&roster.units[i], step.board.haunt[i].uses);
    let state = &mut step.board.state[i];
    let time = enough(seconds, time_left);
    let owed = mana * time * (1.0 - free);
    let paid = enough(owed, state.mana);
    state.mana = (state.mana - owed * paid).at_least(0.0);

    for (c, (want, cast)) in wants.iter().zip(casts).enumerate().take(keyed) {
        let priced = cast.mana_cost > 0.0 || cast.mana_first > 0.0;
        let afforded = if priced { free + (1.0 - free) * paid } else { 1.0 };
        let uses = want * time * afforded;
        if uses <= 0.0 {
            continue;
        }
        let memory = &mut step.board.memory[i].casts[c];
        // In the fights in which it is not worth the time, it is as if it were not there.
        let gone = uses / cast.worth;
        memory.refill.spend(gone);
        memory.used = gone;
        memory.tab.spent(uses);
        if let Some(turn) = &mut memory.turn {
            turn.spend(gone);
        }
        // A channel begins like any cast, and keeps its caster busy long after that.
        let longer = cast.cast_time - WINDOW;
        if longer > 0.0 {
            let casting = &mut step.board.state[i].casting;
            casting.add(uses * longer, longer);
        }
        channeling::begin(&mut step.board.state[i], cast, uses);
        release(step, i, c, uses, events);
    }
    reset(step, i, keyed, events);
}

/// The share of what is `asked` that there is enough for.
pub(super) fn enough(asked: f64, there: f64) -> f64 {
    if asked > there {
        there / asked
    } else {
        1.0
    }
}

/// Gives back the abilities that using another one resets, among the first `keyed`.
fn reset<L: Ledger>(step: &mut Step<L>, i: usize, keyed: usize, events: &Events) {
    let unit = &step.roster.units[i];
    for &(by, reset) in &unit.offense.resets {
        let (by, reset) = (usize::from(by), usize::from(reset));
        if by < keyed && reset < keyed {
            let memory = &mut step.board.memory[i].casts[reset];
            let given = events.used[by] / unit.casts[by].casts;
            memory.refill.restore(given);
        }
    }
}
