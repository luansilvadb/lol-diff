//! What stands between a fighter and its death: going out of reach in time, not being able to die
//! for a while, and a second life.

use super::ledger::{Deed, Ledger};
use super::state::EGG;
use super::step::Step;
use super::thresholds::Fall;
use crate::input::{ControlKind, StateKind};
use crate::outcome::Source;

/// Health a fighter that cannot die is left with, as a share.
const HELD: f64 = 0.01;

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
        let after = fall.remaining(line.seconds, at);
        state.kinds.at_least(kind, after);
        let gone = fall.away(line.seconds, at);
        state.owed += (gone.seconds - fall.unacted).max(0.0);
        state.missed += ready * gone.second_half;
        fall.out.late = fall.out.late.max(ready * gone.seconds / fall.dt);
        state.stayed = if after > 0.0 { 1.0 - ready } else { 0.0 };
        // Nothing past the line lands on someone already untouchable. Where it was not ready the
        // blow goes through, and what is past death goes to the others.
        let spared = ready * (at - fall.reached) * gone.part;
        if L::ACTIVE {
            let by = Source::Effect(usize::from(line.source));
            step.ledger.add(j, by, Deed::Mitigated, spared);
        }
        // Back before the step is over or not, what it was spared is not for it.
        fall.out.away = fall.out.away.max(ready);
        let falls = fall.reached <= 0.0;
        if falls && !fall.again {
            state.up *= ready;
        }
        fall.out.passed += spared + (1.0 - ready) * (-fall.reached).max(0.0);
        let stays = (1.0 - ready) * fall.reached.max(0.0);
        if falls {
            state.stayed = 0.0;
        } else if ready < 1.0 && after > 0.0 {
            state.shelter = ready * at;
        }
        let again = at - (at - fall.reached) * (1.0 - gone.part);
        fall.reached = ready * again + stays;
    }
}

/// Health held at a last sliver for as long as it cannot die.
pub(crate) fn undying<L: Ledger>(step: &mut Step<L>, j: usize, fall: &mut Fall) {
    let (state, unused) = (&mut step.board.state[j], &mut step.board.memory[j].undying);
    let mut floor = HELD * fall.max;
    let kind = StateKind::Undying as usize;
    // Until which part of the step it cannot.
    let until = &mut step.undying[j];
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
        floor *= 1.0 - falls;
        // Damage spilled from others may still bring it back here within the step.
        *until = 1.0 - (under - seconds).max(0.0) / fall.dt;
        state.kinds.at_least(kind, fall.remaining(seconds, floor));
    }
    let there = fall.since(floor.min(fall.before)) / fall.dt;
    if *until > 1.0 - there && fall.before > 0.0 {
        // What lands on it from the floor on until then takes time and no health. Never less than
        // it was: what came after it fell has moved on to others by now.
        let past = floor.min(fall.before) - fall.reached + fall.shrugged;
        let more = (past * (*until - 1.0 + there) / there - fall.shrugged).max(0.0);
        fall.reached += more;
        fall.shrugged += more;
    }
}

/// Up again after a while, with what health its next life has.
pub(crate) fn revive<L: Ledger>(step: &mut Step<L>, j: usize, fall: &mut Fall) {
    let lives = &step.roster.units[j].defense.revives;
    let state = &mut step.board.state[j];
    let (mut dead, mut back, mut spared) = (1.0, 0.0, 0.0);
    let overkill = -fall.reached;
    for (unused, life) in step.board.memory[j].revives.iter_mut().zip(lives) {
        // Where the lives before it were not ready, this one is asked for.
        let used = dead * *unused;
        if used <= 0.0 {
            continue;
        }
        *unused -= used;
        dead -= used;
        back += used * life.share * fall.max;
        if life.exposed {
            // There to be hit all along, doing nothing until it is back.
            let stun = ControlKind::Stun as usize;
            state.holds.at_least(stun, fall.remaining(life.delay, 0.0));
            state.kinds.at_least(EGG, fall.remaining(life.delay, 0.0));
            continue;
        }
        let kind = StateKind::Stasis as usize;
        state.kinds.at_least(kind, fall.remaining(life.delay, 0.0));
        let gone = fall.away(life.delay, 0.0);
        state.owed += (gone.seconds - fall.unacted).max(0.0);
        state.missed = state.missed.max(gone.second_half);
        spared += used * gone.part;
        fall.out.down += used * gone.seconds / fall.dt;
    }
    (state.stayed, state.shelter) = (0.0, 0.0);
    state.up *= 1.0 - dead;
    state.pool += back / (fall.max * (1.0 - dead)).max(1.0e-9);
    fall.out.away = 1.0;
    // What is still coming once it is up again lands on it.
    let spared = (spared + dead) * overkill;
    fall.out.passed += spared;
    fall.reached = back - (overkill - spared);
}
