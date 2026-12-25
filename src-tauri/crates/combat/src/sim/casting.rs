//! Abilities as tanks: each refills with its cooldown and pours out while the fighter can use it.
//! A use comes out over a short window, so a hair more haste or health never moves a whole burst
//! from one side of a death to the other.

use super::constants::{COVERED, MAX_CASTS};
use super::events::Events;
use super::ledger::Ledger;
use super::release::release;
use super::smooth::{covered, ramp};
use super::state::State;
use super::step::Step;
use super::stored;
use crate::model::cast::Waits;
use crate::rules::pace::MAX_HASTE;

pub(crate) fn cast<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) {
    let roster = step.roster;
    let casts = &roster.units[i].casts;
    if casts.is_empty() {
        return;
    }
    let (view, aim, dt) = (&step.view[i], &step.aim[i], step.dt);
    let state = &step.board.state[i];
    let able = view.free * (1.0 - covered(state.silence, dt));
    let grounded = covered(state.ground, dt);
    // What a cleanse would give back, without and with what only the air holds.
    let controlled = [false, true].map(|airborne| held(state, dt, airborne));
    let haste = roster.units[i].stats.ability_haste.clamp(0.0, MAX_HASTE);
    let quicker = (100.0 + haste + view.bonus.ability_haste.max(0.0)) / (100.0 + haste);
    let need = step.under_fire[roster.side(i)];

    let stats = &roster.units[i].stats;
    let state = &mut step.board.state[i];
    let full = stats.mana.max(state.mana);
    state.mana = (state.mana + stats.mana_per_5 / 5.0 * dt).min(full);

    let mut wants = [0.0; MAX_CASTS];
    let (mut seconds, mut mana) = (0.0, 0.0);
    let keyed = casts
        .iter()
        .take_while(|cast| cast.trigger.is_none())
        .count();
    let attack_speed = stats.bonus_attack_speed + view.bonus.attack_speed;
    for (c, (want, cast)) in wants.iter_mut().zip(casts).enumerate().take(keyed) {
        let memory = &mut step.board.memory[i].casts[c];
        let tempo = cast.tempo.map_or(1.0, |(per_bonus, at_most)| {
            1.0 / (1.0 - (per_bonus * attack_speed).clamp(0.0, at_most))
        });
        // Capped only after pouring, or what refills while a full tank drains would be lost.
        memory.charge += cast.recharge * quicker * tempo * dt;
        let mut gate = match cast.waits {
            Waits::Foe => aim.open(cast.range + view.range),
            Waits::Fight => need.max(aim.open(roster.units[i].reach + view.range)),
            Waits::Threat => need,
            // Whether the caster, or anyone on the team for an aid to allies, lacks cover.
            Waits::Wound => match cast.pick {
                Some(_) => {
                    let team = roster.team(roster.side(i));
                    need * team.map(|j| room(step, j, cast.aid)).fold(0.0, f64::max)
                }
                None => need * room(step, i, cast.aid),
            },
            Waits::Controlled => {
                let mut friendly = cast.payload.friendly();
                controlled[usize::from(friendly.any(|p| p.cleanse == Some(true)))]
            }
        };
        gate *= stored::ready(step, i, c);
        let memory = &step.board.memory[i].casts[c];
        // The gate limits the flow, not the amount stored, or the step length would change how
        // fast a half-open gate drains the tank.
        // A dash cannot be used rooted to the ground, and a cleanse works while controlled.
        let usable = match cast.waits {
            Waits::Controlled => 1.0,
            _ if cast.dash > 0.0 => able * (1.0 - grounded),
            _ => able,
        };
        // One ready in half of the fights is used there as in any other, so on average it comes
        // out at half the pace, not in half the time.
        let pace = memory.ready / cast.window;
        *want = memory.charge.min(gate * usable * dt * pace);
        seconds += *want * cast.cast_time;
        mana += *want * cast.mana_cost;
    }
    // Neither the time of the step nor the mana can be overspent. Time shrinks everything
    // together; missing mana only what costs some.
    let state = &mut step.board.state[i];
    let time = if seconds > dt * view.free {
        dt * view.free / seconds
    } else {
        1.0
    };
    let paid = if mana * time > state.mana {
        state.mana / (mana * time)
    } else {
        1.0
    };
    state.mana = (state.mana - mana * time * paid).max(0.0);
    events.spent = 0.0;

    for (c, (want, cast)) in wants.iter().zip(casts).enumerate().take(keyed) {
        let afforded = if cast.mana_cost > 0.0 { paid } else { 1.0 };
        let uses = want * time * afforded;
        events.spent += uses * cast.cast_time;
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

/// How much of the step is lost to control: what a cleanse would give back.
fn held(state: &State, dt: f64, airborne: bool) -> f64 {
    let stun = state.stun - if airborne { 0.0 } else { state.airborne };
    let controls = [stun.max(0.0), state.root, state.silence, state.disarm];
    let longest = controls.into_iter().fold(state.ground, f64::max);
    covered(longest, dt).max(state.slow_share * covered(state.slow_left, dt))
}

/// 1 for someone with no unused heals or shields, 0 for someone with plenty: casting more on them
/// would only waste it and the mana. `aid` is what one use would add: the band is never narrower
/// than twice that, or each cast would overshoot the last correction and the flow would swing.
fn room<L: Ledger>(step: &Step<L>, i: usize, aid: f64) -> f64 {
    let state = &step.board.state[i];
    let cover = state.mending.total() + state.shields.total() + state.wards.total();
    let plenty = (COVERED * step.roster.units[i].stats.health).max(2.0 * aid);
    1.0 - ramp(cover, 0.0, plenty)
}
