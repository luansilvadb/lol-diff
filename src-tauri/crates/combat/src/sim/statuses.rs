//! Time passing over one fighter, then what was just put on it.

use super::constants::MAX_SIDE;
use super::inbox::{Grant, Inbox};
use super::ledger::Ledger;
use super::smooth::refreshed;
use super::step::Step;

pub(crate) fn pass<L: Ledger>(step: &mut Step<L>, j: usize) {
    let dt = step.dt;
    let less = |left: &mut f64| *left = (*left - dt).max(0.0);
    let state = &mut step.board.state[j];
    less(&mut state.stun);
    less(&mut state.root);
    less(&mut state.silence);
    less(&mut state.disarm);
    less(&mut state.slow_left);
    less(&mut state.wounded_left);
    state.kinds.iter_mut().for_each(less);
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
                // Casts come in fractions, so the time of each must add up.
                let left = &mut step.board.state[to].kinds[kind];
                *left = refreshed(*left, seconds, times);
            }
            Grant::Blocked { to, times } => {
                let shield = &mut step.board.state[to].spell_shield;
                *shield = (*shield - times).max(0.0);
            }
        }
    }
    step.grants.clear();
}
