//! Abilities as tanks: each refills with its cooldown and pours out while the fighter can use it.
//! A use comes out over a short window, so a hair more haste or health never moves a whole burst
//! from one side of a death to the other.

use super::constants::{COVERED, MAX_CASTS};
use super::events::Events;
use super::ledger::Ledger;
use super::release::release;
use super::smooth::{covered, ramp};
use super::step::Step;
use super::stored;
use crate::model::cast::Waits;

pub(crate) fn cast<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) {
    let roster = step.roster;
    let casts = &roster.units[i].casts;
    if casts.is_empty() {
        return;
    }
    let (view, aim, dt) = (step.view[i], step.aim[i], step.dt);
    let able = view.free * (1.0 - covered(step.board.state[i].silence, dt));
    let need = step.under_fire[roster.side(i)];
    // Whether the caster, and whether anyone on the team, still lacks cover.
    let own_room = room(step, i);
    let team = roster.team(roster.side(i));
    let team_room = team.map(|j| room(step, j)).fold(0.0, f64::max);

    let mut wants = [0.0; MAX_CASTS];
    let (mut seconds, mut mana) = (0.0, 0.0);
    for (c, (want, cast)) in wants.iter_mut().zip(casts).enumerate() {
        let memory = &mut step.board.memory[i].casts[c];
        // Capped only after pouring, or what refills while a full tank drains would be lost.
        memory.charge += cast.recharge * dt;
        let cover = if cast.pick.is_some() {
            team_room
        } else {
            own_room
        };
        let mut gate = match cast.waits {
            Waits::Foe => aim.open(cast.range + view.range),
            Waits::Fight => need.max(aim.open(roster.units[i].reach + view.range)),
            Waits::Threat => need,
            Waits::Wound => need * cover,
        };
        gate *= stored::ready(step, i, c);
        let memory = &step.board.memory[i].casts[c];
        // The gate limits the flow, not the amount stored, or the step length would change how
        // fast a half-open gate drains the tank.
        *want = memory.charge.min(gate * able * dt / cast.window);
        seconds += *want * cast.cast_time;
        mana += *want * cast.mana_cost;
    }
    // Neither the time of the step nor the mana can be overspent: everything shrinks together.
    let state = &mut step.board.state[i];
    let mut scale: f64 = 1.0;
    if seconds > dt * view.free {
        scale = scale.min(dt * view.free / seconds);
    }
    if mana > state.mana {
        scale = scale.min(state.mana / mana);
    }
    state.mana = (state.mana - mana * scale).max(0.0);
    events.spent = seconds * scale;

    for (c, (want, cast)) in wants.iter().zip(casts).enumerate() {
        let uses = want * scale;
        let memory = &mut step.board.memory[i].casts[c];
        memory.charge = (memory.charge - uses).min(cast.stored);
        if uses > 0.0 {
            release(step, i, c, uses, events);
        }
    }
    for &(by, reset) in &roster.units[i].offense.resets {
        let (by, reset) = (usize::from(by), usize::from(reset));
        if by < casts.len() && reset < casts.len() {
            let memory = &mut step.board.memory[i].casts[reset];
            let given = events.used[by] / casts[by].casts;
            memory.charge = (memory.charge + given).min(casts[reset].stored);
        }
    }
}

/// 1 for someone with no unused heals or shields, 0 for someone with plenty: casting more on them
/// would only waste it and the mana.
fn room<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let state = &step.board.state[i];
    let cover = state.mending.total() + state.shields.total() + state.wards.total();
    let plenty = COVERED * step.roster.units[i].stats.health;
    1.0 - ramp(cover, 0.0, plenty)
}
