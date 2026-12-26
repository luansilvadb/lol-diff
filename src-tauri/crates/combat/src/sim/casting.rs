//! Abilities as tanks: each pours out while the fighter can use it, and what poured out is back a
//! cooldown later. A use comes out over a short window, so a hair more haste or health never moves
//! a whole burst from one side of a death to the other.

use super::aim::Aim;
use super::constants::{COVERED, MAX_CASTS, MAX_SIDE, WINDOW};
use super::events::Events;
use super::ledger::Ledger;
use super::release::release;
use super::smooth::{covered, ramp, Bounds};
use super::state::State;
use super::step::Step;
use super::stored;
use super::tags::tagged;
use crate::input::Tag;
use crate::model::amount::Live;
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
    let quicker = (100.0 + haste + view.bonus.ability_haste.at_least(0.0)) / (100.0 + haste);
    let need = step.under_fire[roster.side(i)];

    let stats = &roster.units[i].stats;
    let state = &mut step.board.state[i];
    let full = stats.mana.at_least(state.mana);
    state.mana = (state.mana + stats.mana_per_5 / 5.0 * dt * roster.stretch).at_most(full);
    // What is left of long casts begun before.
    let time_left = (dt * view.free - state.casting.tick(dt)).at_least(0.0);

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
        let pace = cast.recharge * quicker * tempo;
        memory.refill.pass(roster.regained(pace, cast.stored) * dt);
        if let Some(turn) = &mut memory.turn {
            turn.pass(roster.regained(1.0 / cast.wait, 1.0) * dt);
        }
        let mut gate = match cast.waits {
            Waits::Foe => match cast.needs {
                None => aim.open(cast.range + view.range),
                Some(tag) => carrying(step, i, tag).open(cast.range + view.range),
            },
            Waits::Fight => need.at_least(aim.open(roster.units[i].reach + view.range)),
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
        let turn = memory.turn.as_ref().map_or(f64::INFINITY, |t| t.at_hand());
        let ready = memory.refill.at_hand().at_most(turn);
        *want = ready.at_most(gate * usable * dt * memory.pace) * cast.worth;
        let aiming = match cast.waits {
            Waits::Foe => roster.tuning.aiming,
            _ => 0.0,
        };
        seconds += *want * (cast.cast_time.at_most(WINDOW) + aiming);
        mana += *want * cast.mana_cost;
    }
    // Neither the time of the step nor the mana can be overspent. Time shrinks everything
    // together; missing mana only what costs some.
    let state = &mut step.board.state[i];
    let time = if seconds > time_left {
        time_left / seconds
    } else {
        1.0
    };
    let paid = if mana * time > state.mana {
        state.mana / (mana * time)
    } else {
        1.0
    };
    state.mana = (state.mana - mana * time * paid).at_least(0.0);

    for (c, (want, cast)) in wants.iter().zip(casts).enumerate().take(keyed) {
        let afforded = if cast.mana_cost > 0.0 { paid } else { 1.0 };
        let uses = want * time * afforded;
        if uses <= 0.0 {
            continue;
        }
        let memory = &mut step.board.memory[i].casts[c];
        // In the fights in which it is not worth the time, it is as if it were not there.
        let gone = uses / cast.worth;
        memory.refill.spend(gone);
        if let Some(turn) = &mut memory.turn {
            turn.spend(gone);
        }
        // A channel begins like any cast, and keeps its caster busy long after that.
        let longer = cast.cast_time - WINDOW;
        if longer > 0.0 {
            let casting = &mut step.board.state[i].casting;
            casting.add(uses * longer, longer);
        }
        release(step, i, c, uses, events);
    }
    for &(by, reset) in &roster.units[i].offense.resets {
        let (by, reset) = (usize::from(by), usize::from(reset));
        if by < keyed && reset < keyed {
            let memory = &mut step.board.memory[i].casts[reset];
            let given = events.used[by] / casts[by].casts;
            memory.refill.restore(given);
        }
    }
}

/// Whom something that needs `tag` on them can go to.
pub(crate) fn carrying<L: Ledger>(step: &Step<L>, i: usize, tag: Tag) -> Aim {
    let aim = &step.aim[i];
    let mut on = [0.0; MAX_SIDE];
    for (k, on) in on.iter_mut().enumerate().take(aim.count) {
        *on = tagged(step.roster, step.board, step.dt, aim.first + k, tag);
    }
    aim.only(on)
}

/// How much of the step is lost to control: what a cleanse would give back.
fn held(state: &State, dt: f64, airborne: bool) -> f64 {
    let stun = state.stun - if airborne { 0.0 } else { state.airborne };
    let controls = [stun.at_least(0.0), state.root, state.silence, state.disarm];
    let longest = controls.into_iter().fold(state.ground, f64::max);
    covered(longest, dt).at_least(state.slow_share * covered(state.slow_left, dt))
}

/// 1 for someone with no unused heals or shields, 0 for someone with plenty: casting more on them
/// would only waste it and the mana. `aid` is what one use would add: the band is never narrower
/// than twice that, or each cast would overshoot the last correction and the flow would swing.
fn room<L: Ledger>(step: &Step<L>, i: usize, aid: f64) -> f64 {
    let state = &step.board.state[i];
    let cover = state.mending.total() + state.shields.total() + state.wards.total();
    let plenty = (COVERED * step.roster.units[i].stats.health).at_least(2.0 * aid);
    1.0 - ramp(cover + coming(step, i), 0.0, plenty)
}

/// Shields about to come up on their own at the pace health is falling, by the part of the step
/// they will be there for: someone right at the line is as covered as someone right past it.
fn coming<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let (unit, state) = (&step.roster.units[i], &step.board.state[i]);
    let falling = state.losing * step.dt;
    if falling <= 0.0 {
        return 0.0;
    }
    let calm = Live::default();
    let max = (unit.stats.health + state.extra) * state.up;
    let lines = step.board.memory[i].lifelines.iter();
    lines
        .zip(&unit.defense.lifelines)
        .filter(|(unused, _)| **unused > 0.0)
        .map(|(unused, line)| {
            let past = (line.below * max + falling - state.health) / falling;
            let shield = line.shield.on(line.shield.user(&calm), i, 1.0 - line.below);
            unused * past.clamp(0.0, 1.0) * shield * (1.0 + unit.stats.heal_shield_power)
        })
        .sum()
}
