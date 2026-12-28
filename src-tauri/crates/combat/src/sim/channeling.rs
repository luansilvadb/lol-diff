//! Casts their caster stands still for, and channels that end when it is stunned, silenced or
//! knocked up: what they had yet to do is lost, and whoever was at it is free again once it can act.

use super::constants::WINDOW;
use super::gather;
use super::ledger::Ledger;
use super::memory::Burning;
use super::smooth::Bounds;
use super::state::State;
use super::step::Step;
use super::tether;
use crate::input::ControlKind;
use crate::model::cast::Cast;

/// The share of the pending time of a fighter that channels owe, which alone is cut with them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Owed {
    pub casting: Burning,
    pub planted: Burning,
    pub busy: f64,
}

/// Takes the `lost` share of what channels owe off what the fighter has pending.
fn cut(state: &mut State, lost: f64) {
    let owed = &mut state.broken;
    for (all, part) in [(&mut state.casting, &mut owed.casting), (&mut state.planted, &mut owed.planted)] {
        let gone = part.uses * lost;
        part.uses -= gone;
        all.uses = (all.uses - gone).at_least(0.0);
    }
    let gone = owed.busy * lost;
    owed.busy -= gone;
    state.busy = (state.busy - gone).at_least(0.0);
}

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
        if still > 0.0 {
            state.broken.planted.add(uses * still, still);
        }
        let longer = cast.cast_time - WINDOW;
        if longer > 0.0 {
            state.broken.casting.add(uses * longer, longer);
        }
    }
}

/// Lets a step go by, and ends the channels of `i` in as many of the fights as somebody stopped it
/// during the last step.
/// A stun comes a bit at a time like any other use, and each bit of it meets the caster in fights
/// that the others did not: it is of all that began that it takes a part, not of what is left.
pub(crate) fn end<L: Ledger>(step: &mut Step<L>, i: usize) {
    let state = &mut step.board.state[i];
    state.planted.tick(step.dt);
    state.broken.planted.tick(step.dt);
    for c in step.roster.units[i].lingering.breaks.each() {
        tether::pass(&mut step.board.memory[i].casts[c].tethered, step.dt);
    }
    let left = broken(state, step.dt);
    state.broken.casting.tick(step.dt);
    let Some(left) = left else {
        return;
    };
    let memory = &mut step.board.memory[i];
    for c in step.roster.units[i].lingering.breaks.each() {
        let cast = &mut memory.casts[c];
        cast.channel *= left;
        cast.own.uses *= left;
        cast.foes
            .iter_mut()
            .for_each(|burning| burning.uses *= left);
        memory.late.iter_mut().for_each(|late| late.cut(c, left));
        let states = &mut step.board.state;
        tether::release(&mut cast.tethered, step.roster.foes(i), states, 1.0 - left);
    }
    let roster = step.roster;
    for c in roster.units[i].lingering.breaks.each() {
        gather::broken(step, (i, c), 1.0 - left);
    }
}

/// Ticks the channels and, when somebody stopped them, cuts what is pending. Returns the share that
/// goes on.
fn broken(state: &mut State, dt: f64) -> Option<f64> {
    if state.channels.uses <= 0.0 {
        return None;
    }
    let (had, now) = (
        state.unbroken,
        (state.unbroken - state.stopped).at_least(0.0),
    );
    state.unbroken = now;
    state.channels.tick(dt);
    if now >= had {
        return None;
    }
    let left = now / had;
    cut(state, 1.0 - left);
    Some(left)
}
