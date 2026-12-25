//! Time passing over one fighter, then what was just put on it.

use super::constants::MAX_SIDE;
use super::inbox::Inbox;
use super::smooth::ramp;
use super::state::State;

pub(crate) fn pass(state: &mut State, dt: f64) {
    let less = |left: &mut f64| *left = (*left - dt).max(0.0);
    less(&mut state.stun);
    less(&mut state.root);
    less(&mut state.silence);
    less(&mut state.slow_left);
    less(&mut state.wounded_left);
    less(&mut state.stasis_left);
    if state.revive_health > 0.0 {
        let back = state.revive_health * ramp(dt - state.revive_left, 0.0, dt);
        state.health += back;
        state.revive_health -= back;
    }
    less(&mut state.revive_left);
}

/// Shields fade evenly and are gone when their time ends. Called with half a step before they
/// absorb and half after, so they stand at their average over the step.
pub(crate) fn fade(state: &mut State, dt: f64) {
    let kept = if state.shield_left > dt {
        1.0 - dt / state.shield_left
    } else {
        0.0
    };
    state.shield.iter_mut().for_each(|shield| *shield *= kept);
    state.shield_left = (state.shield_left - dt).max(0.0);
}

/// `shred_caps` is the most stacks each enemy can put here.
pub(crate) fn receive(state: &mut State, inbox: &Inbox, shred_caps: &[f64; MAX_SIDE]) {
    state.stun += inbox.stun;
    state.root += inbox.root;
    state.silence += inbox.silence;
    if inbox.slow_seconds > 0.0 {
        state.slow_share = (state.slow_share * state.slow_left + inbox.slow_weight)
            / (state.slow_left + inbox.slow_seconds);
        refresh(&mut state.slow_left, inbox.slow_seconds, inbox.slow_longest);
    }
    refresh(
        &mut state.wounded_left,
        inbox.wound_seconds,
        inbox.wound_longest,
    );
    for ((stacks, hits), cap) in state.shred.iter_mut().zip(inbox.shred).zip(shred_caps) {
        *stacks = (*stacks + hits).min(*cap);
    }
}

/// Adds shields that last `seconds`, by giver.
pub(crate) fn shield(state: &mut State, amounts: &[f64; MAX_SIDE], seconds: f64) {
    let held: f64 = state.shield.iter().sum();
    let new: f64 = amounts.iter().sum();
    if new <= 0.0 {
        return;
    }
    state.shield_left = (state.shield_left * held + seconds * new) / (held + new);
    for (shield, amount) in state.shield.iter_mut().zip(amounts) {
        *shield += amount;
    }
}

/// Applying again refreshes a duration instead of piling it up.
fn refresh(left: &mut f64, added: f64, longest: f64) {
    *left = (*left + added).min(left.max(longest));
}
