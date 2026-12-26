//! What stands between a fighter and its death: going out of reach in time, not being able to die
//! for a while, and a second life.

use super::ledger::{Deed, Ledger};
use super::step::Step;
use super::thresholds::Fall;
use crate::input::StateKind;
use crate::outcome::Source;

/// Health a fighter that cannot die is left with, as a share.
const HELD: f64 = 0.01;

/// Full healths of overkill past which a floor covering almost none of the step stops mattering.
const OUT_OF_REACH: f64 = 4.0;

/// Out of everyone's reach from its line on, in the fights in which it was ready.
pub(crate) fn stasis<L: Ledger>(step: &mut Step<L>, j: usize, fall: &mut Fall) {
    let lines = &step.roster.units[j].defense.stasis;
    let state = &mut step.board.state[j];
    for (unused, line) in step.board.memory[j].stasis.iter_mut().zip(lines) {
        let at = (line.below * fall.max).min(fall.before);
        if *unused <= 0.0 || fall.reached >= at {
            continue;
        }
        let ready = std::mem::take(unused);
        let kind = StateKind::Stasis as usize;
        state.kinds[kind] = state.kinds[kind].max(fall.remaining(line.seconds, at));
        let gone = fall.since(at);
        state.owed += (gone - fall.unacted).clamp(0.0, line.seconds);
        fall.out.late = fall.out.late.max(ready * gone / fall.dt);
        state.stayed = 1.0 - ready;
        // Nothing past the line lands on someone already untouchable. Where it was not ready the
        // blow goes through, and what is past death goes to the others.
        let spared = ready * (at - fall.reached);
        if L::ACTIVE {
            let by = Source::Effect(usize::from(line.source));
            step.ledger.add(j, by, Deed::Mitigated, spared);
        }
        fall.out.away = fall.out.away.max(ready);
        let falls = fall.reached <= 0.0;
        if falls && !fall.again {
            state.up *= ready;
        }
        fall.out.passed += spared + (1.0 - ready) * (-fall.reached).max(0.0);
        let stays = (1.0 - ready) * fall.reached.max(0.0);
        if falls {
            state.stayed = 0.0;
        } else if ready < 1.0 {
            state.shelter = ready * at;
        }
        fall.reached = ready * at + stays;
    }
}

/// Health held at a last sliver for as long as it cannot die.
pub(crate) fn undying<L: Ledger>(step: &mut Step<L>, j: usize, fall: &mut Fall) {
    let (state, unused) = (&mut step.board.state[j], &mut step.board.memory[j].undying);
    let mut floor = HELD * fall.max;
    let kind = StateKind::Undying as usize;
    // By the part of the step it covers: a sliver of time left protects a sliver.
    let held = &mut step.undying[j];
    if *unused > 0.0 && fall.reached <= floor {
        let ready = std::mem::take(unused);
        // With that second life, being there in some of the fights is that much of it in all.
        let part = if fall.again { ready } else { 1.0 };
        let seconds = step.roster.units[j].defense.undying.0 * part;
        let under = fall.since(floor);
        // Where it was not ready this is the end. What is left above nothing, at most a sliver,
        // tells how far through the line it went.
        let falls = (part - ready) * (1.0 - fall.reached / floor.max(1.0e-9)).clamp(0.0, 1.0);
        fall.out.passed += falls * (-fall.reached).max(0.0);
        fall.out.away = fall.out.away.max(falls);
        state.up *= 1.0 - falls;
        state.unspared = falls;
        floor *= 1.0 - falls;
        // Damage spilled from others may still bring it back here within the step.
        *held = (seconds / under.max(1.0e-9)).min(1.0);
        state.kinds[kind] = state.kinds[kind].max(fall.remaining(seconds, floor));
    }
    // A lower floor the less of the step is covered, not a blend: it must hold however many
    // times the lines are looked at.
    if *held > 0.0 && fall.before > 0.0 {
        let least = floor.min(fall.before) - (1.0 - *held) * OUT_OF_REACH * fall.max;
        fall.reached = fall.reached.max(least);
    }
}

/// Up again after a while, with what health its next life has.
pub(crate) fn revive<L: Ledger>(step: &mut Step<L>, j: usize, fall: &mut Fall) {
    let lives = &step.roster.units[j].defense.revives;
    let state = &mut step.board.state[j];
    let (mut dead, mut back) = (1.0, 0.0);
    let after = fall.since(0.0);
    for (unused, life) in step.board.memory[j].revives.iter_mut().zip(lives) {
        // Where the lives before it were not ready, this one is asked for.
        let used = dead * *unused;
        if used <= 0.0 {
            continue;
        }
        *unused -= used;
        dead -= used;
        back += used * life.share * fall.max;
        let stasis = &mut state.kinds[StateKind::Stasis as usize];
        *stasis = stasis.max((life.delay - after).max(0.0));
        state.owed += (after - fall.unacted).clamp(0.0, life.delay);
    }
    (state.stayed, state.shelter) = (0.0, 0.0);
    state.up *= 1.0 - dead;
    state.pool += back / (fall.max * (1.0 - dead)).max(1.0e-9);
    fall.out.away = 1.0;
    fall.out.passed -= fall.reached;
    fall.reached = back;
}
