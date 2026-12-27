//! Casts their caster stands still for, and channels that end when it is stunned, silenced or
//! knocked up: what they had yet to do is lost, and whoever was at it is free again once it can act.

use super::ledger::Ledger;
use super::smooth::Bounds;
use super::state::State;
use super::step::Step;
use crate::input::ControlKind;
use crate::model::cast::Cast;

/// Whether one of these controls puts an end to what its target is channeling.
pub(crate) fn stops(controls: &[(ControlKind, f64)]) -> bool {
    use ControlKind::{Airborne, Silence, Sleep, Stun};
    let ends = |kind| matches!(kind, Airborne | Silence | Sleep | Stun);
    controls.iter().any(|(kind, _)| ends(*kind))
}

/// Begins `uses` of a cast that keeps its caster in place or that can be stopped.
#[inline]
pub(crate) fn begin(state: &mut State, cast: &Cast, uses: f64) {
    // The charge and the channel of one key run over the same seconds: it stands for the longer.
    let channel = if cast.stands { cast.lasts } else { 0.0 };
    let still = channel.max(cast.rooted);
    if still > 0.0 {
        state.planted.add(uses * still, still);
    }
    if cast.breaks && cast.lasts > 0.0 {
        let (before, all) = (state.channels.uses, state.channels.uses + uses);
        state.unbroken = (state.unbroken * before + uses) / all;
        state.channels.add(uses, cast.lasts);
    }
}

/// Lets a step go by, and ends the channels of `i` in as many of the fights as somebody stopped it
/// during the last step.
/// A stun comes a bit at a time like any other use, and each bit of it meets the caster in fights
/// that the others did not: it is of all that began that it takes a part, not of what is left.
pub(crate) fn end<L: Ledger>(step: &mut Step<L>, i: usize) {
    let state = &mut step.board.state[i];
    state.planted.tick(step.dt);
    if state.channels.uses <= 0.0 {
        return;
    }
    let (had, now) = (
        state.unbroken,
        (state.unbroken - state.stopped).at_least(0.0),
    );
    state.unbroken = now;
    state.channels.tick(step.dt);
    if now >= had {
        return;
    }
    let left = now / had;
    state.planted.uses *= left;
    state.casting.uses *= left;
    state.busy *= left;
    let memory = &mut step.board.memory[i];
    for c in step.roster.units[i].lingering.breaks.each() {
        let cast = &mut memory.casts[c];
        cast.channel *= left;
        cast.own.uses *= left;
        cast.foes
            .iter_mut()
            .for_each(|burning| burning.uses *= left);
        memory.late.iter_mut().for_each(|late| late.cut(c, left));
    }
}
