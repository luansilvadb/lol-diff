//! What a channel holds its target with: a suppression lasts only as long as the one keeping it up.

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::state::State;
use super::step::Step;
use crate::input::ControlKind::{Airborne, Stun};

/// Seconds in the air already on their way to each enemy of `i` this step.
pub(crate) fn sent<L: Ledger>(step: &Step<L>, i: usize) -> [f64; MAX_SIDE] {
    let mut sent = [0.0; MAX_SIDE];
    for (sent, j) in sent.iter_mut().zip(step.roster.foes(i)) {
        *sent = step.inbox[j].holds[Airborne as usize];
    }
    sent
}

/// Remembers what cast `c` of `i` added since `before`.
pub(crate) fn keep<L: Ledger>(step: &mut Step<L>, (i, c): (usize, usize), before: &[f64; MAX_SIDE]) {
    let now = sent(step, i);
    let held = &mut step.board.memory[i].casts[c].tethered;
    for (held, (now, before)) in held.iter_mut().zip(now.iter().zip(before)) {
        *held += (now - before).max(0.0);
    }
}

/// Lets `part` of what is still held go.
pub(crate) fn release(held: &mut [f64; MAX_SIDE], foes: impl Iterator<Item = usize>, states: &mut [State], part: f64) {
    for (held, j) in held.iter_mut().zip(foes) {
        let gone = *held * part;
        *held -= gone;
        for kind in [Airborne, Stun] {
            let left = &mut states[j].holds.left[kind as usize];
            *left = (*left - gone).max(0.0);
        }
    }
}

/// The hold runs out with the clock, like what it put on its targets.
pub(crate) fn pass(held: &mut [f64; MAX_SIDE], dt: f64) {
    held.iter_mut().for_each(|left| *left = (*left - dt).max(0.0));
}
