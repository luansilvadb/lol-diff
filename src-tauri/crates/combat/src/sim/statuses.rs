//! Time passing over one fighter, then what was just put on it.

use super::constants::{MAX_CASTS, MAX_SIDE};
use super::inbox::{Grant, Inbox};
use super::ledger::Ledger;
use super::smooth::refreshed;
use super::step::Step;
use crate::input::StateKind;

pub(crate) fn pass<L: Ledger>(step: &mut Step<L>, j: usize) {
    let dt = step.dt;
    let less = |left: &mut f64| *left = (*left - dt).max(0.0);
    let state = &mut step.board.state[j];
    // What is owed is given back only once it is there to act.
    let there = (dt - state.kinds[StateKind::Stasis as usize]).max(0.0);
    state.owed = (state.owed - there).max(0.0);
    less(&mut state.stun);
    less(&mut state.airborne);
    less(&mut state.ground);
    less(&mut state.root);
    less(&mut state.silence);
    less(&mut state.disarm);
    less(&mut state.slow_left);
    less(&mut state.wounded_left);
    less(&mut state.veil_left);
    if state.veil_left <= 0.0 {
        state.veil = 0.0;
    }
    state.kinds.iter_mut().for_each(less);
    if state.kinds[StateKind::Stasis as usize] <= 0.0 {
        (state.stayed, state.shelter) = (0.0, 0.0);
    }
    for (left, _) in &mut step.board.memory[j].mods {
        less(left);
    }
}

/// `shred_caps` is the most stacks each enemy can put here.
pub(crate) fn receive<L: Ledger>(
    step: &mut Step<L>,
    j: usize,
    inbox: &Inbox,
    shred_caps: &[f64; MAX_SIDE],
) {
    let state = &mut step.board.state[j];
    state.stun += inbox.stun;
    state.airborne += inbox.airborne;
    state.ground += inbox.ground;
    state.root += inbox.root;
    state.silence += inbox.silence;
    state.disarm += inbox.disarm;
    if inbox.slow_seconds > 0.0 {
        state.slow_share = (state.slow_share * state.slow_left + inbox.slow_weight)
            / (state.slow_left + inbox.slow_seconds);
        state.slow_left =
            (state.slow_left + inbox.slow_seconds).min(state.slow_left.max(inbox.slow_longest));
    }
    state.wounded_left =
        (state.wounded_left + inbox.wound_seconds).min(state.wounded_left.max(inbox.wound_longest));
    for ((stacks, hits), cap) in state.shred.iter_mut().zip(inbox.shred).zip(shred_caps) {
        *stacks = (*stacks + hits).min(*cap);
    }
}

/// Modifiers and states granted during the step, once everyone has acted.
pub(crate) fn granted<L: Ledger>(step: &mut Step<L>) {
    for n in 0..step.grants.len() {
        match step.grants[n] {
            Grant::Mod {
                to,
                id,
                size,
                times,
            } => {
                let id = usize::from(id);
                let seconds = step.roster.mods[id].seconds;
                let held = &mut step.board.memory[to].mods[id];
                held.0 = refreshed(held.0, seconds, times);
                held.1 = size;
            }
            Grant::State {
                to,
                kind,
                seconds,
                times,
            } => {
                let state = &mut step.board.state[to];
                // Casts come in fractions, so the time of each must add up.
                if kind == StateKind::SpellShield {
                    state.veil = (state.veil + times).min(1.0);
                    state.veil_left = refreshed(state.veil_left, seconds, times);
                } else {
                    if kind == StateKind::Stasis {
                        (state.stayed, state.shelter) = (0.0, 0.0);
                    }
                    let left = &mut state.kinds[kind as usize];
                    *left = refreshed(*left, seconds, times);
                }
            }
            Grant::Blocked { to, times } => {
                let state = &mut step.board.state[to];
                let cast = state.veil.min(times);
                state.veil -= cast;
                state.spell_shield = (state.spell_shield - (times - cast)).max(0.0);
            }
            Grant::Cleanse {
                to,
                airborne,
                times,
            } => {
                let state = &mut step.board.state[to];
                let left = 1.0 - times.min(1.0);
                let in_the_air = state.airborne;
                let lifted = [
                    &mut state.stun,
                    &mut state.root,
                    &mut state.silence,
                    &mut state.disarm,
                    &mut state.ground,
                    &mut state.slow_left,
                ];
                lifted.into_iter().for_each(|seconds| *seconds *= left);
                if airborne {
                    state.airborne *= left;
                } else {
                    state.stun += in_the_air * (1.0 - left);
                }
            }
            Grant::Refund {
                to,
                abilities,
                share,
                amount,
                times,
            } => {
                let casts = &step.roster.units[to].casts;
                for (c, cast) in casts.iter().enumerate().take(MAX_CASTS) {
                    if abilities & (1 << c) == 0 {
                        continue;
                    }
                    let charge = &mut step.board.memory[to].casts[c].charge;
                    let given = if share {
                        (1.0 - *charge).clamp(0.0, 1.0) * amount.min(1.0) * times.min(1.0)
                    } else {
                        amount * times * cast.recharge
                    };
                    *charge = (*charge + given).min(cast.stored);
                }
            }
            Grant::ClearDeferred { to, times } => {
                step.board.state[to].deferred.uses *= 1.0 - times.min(1.0);
            }
        }
    }
    step.grants.clear();
}
