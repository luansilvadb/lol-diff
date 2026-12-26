//! What happens once, as health gets low. The moment health crosses the line is worked out inside
//! the step, so a hair more damage moves it by a hair and never switches a whole step on or off.

use super::constants::MAX_SIDE;
use super::ledger::{Deed, Ledger};
use super::state::State;
use super::step::Step;
use crate::input::StateKind;
use crate::outcome::Source;

/// Health a fighter that cannot die is left with, as a share.
const HELD: f64 = 0.01;

/// Full healths of overkill past which a floor covering almost none of the step stops mattering.
const OUT_OF_REACH: f64 = 4.0;

/// Seconds of the step left when health went through `line`, from `before` on the way to `after`.
fn since(dt: f64, before: f64, after: f64, line: f64) -> f64 {
    let fallen = (before - after).max(1.0e-12);
    (1.0 - ((before - line) / fallen).clamp(0.0, 1.0)) * dt
}

/// Seconds of a `lasting` effect that are left at the end of the step it began in like that.
fn remaining(lasting: f64, dt: f64, before: f64, after: f64, line: f64) -> f64 {
    (lasting - since(dt, before, after, line)).max(0.0)
}

/// What crossing a line did to the damage still looking for a target.
#[derive(Clone, Copy, Default)]
pub(crate) struct Crossed {
    /// Damage aimed past a line that took the fighter out of reach, which goes to the others.
    pub passed: f64,
    /// In how many of the fights it left everyone's reach, and so takes no one's overkill from now
    /// on. It must not depend on passed being above zero: dying exactly at zero is dying too.
    pub away: f64,
    /// Share of the step it spent out of reach after that.
    pub late: f64,
}

/// Adjusts the health fighter `j` `reached` this step, having started it at `before`.
pub(crate) fn cross<L: Ledger>(
    step: &mut Step<L>,
    j: usize,
    before: f64,
    reached: &mut f64,
) -> Crossed {
    let mut out = Crossed::default();
    let roster = step.roster;
    let unit = &roster.units[j];
    let (sheet, dt) = (unit.stats.health + step.board.state[j].extra, step.dt);
    // The bar over all the fights, of which there is less once it fell in some.
    let max = sheet * step.board.state[j].up;
    let local = roster.local(j);
    let live = step.view[j].live();
    let power = (1.0 + unit.stats.heal_shield_power) * step.board.state[j].up;
    let hit = &step.inbox[j];
    // What it already did not do this step, for being about to leave.
    let unacted = (1.0 - step.view[j].lasts) * dt;
    let memory = &mut step.board.memory[j];
    let state: &mut State = &mut step.board.state[j];

    if state.shelter > 0.0 && *reached <= state.shelter {
        // Whoever had no stasis ready is gone now, and only the ones in it are left.
        out.passed += state.shelter - *reached;
        out.away = 1.0;
        *reached = state.shelter;
        state.up *= 1.0 - state.stayed;
        (state.stayed, state.shelter) = (0.0, 0.0);
        return out;
    }
    for (unused, line) in memory.lifelines.iter_mut().zip(&unit.defense.lifelines) {
        let at = line.below * max;
        if *unused <= 0.0 || *reached >= at {
            continue;
        }
        // Being there in some of the fights is worth that much of it in all of them.
        let there = std::mem::take(unused);
        let power = power * there;
        let left = remaining(line.seconds, dt, before, *reached, at);
        let value = |amount: &crate::model::amount::Amount| {
            amount.on(amount.user(&live), j, 1.0 - line.below) * power
        };
        let (heal, shield) = (value(&line.heal), value(&line.shield));
        if shield > 0.0 {
            state.felt.shielded += there;
        }
        *reached += heal;
        // What the shield covers past the line is used at once; the rest stands and fades. One
        // against magic only covers the magic part of what crossed.
        let total: f64 = hit.damage.iter().sum();
        let covers = if line.magic_only && total > 0.0 {
            (hit.magic / total).min(1.0)
        } else {
            1.0
        };
        let used = (at - *reached).clamp(0.0, shield) * covers;
        *reached += used;
        state.pool += (heal + used) / max.max(1.0e-9);
        let mut given = [0.0; MAX_SIDE];
        given[local] = (shield - used) * (left / line.seconds);
        let pool = if line.magic_only {
            &mut state.wards
        } else {
            &mut state.shields
        };
        pool.add(&given, left);
        if L::ACTIVE {
            let by = Source::Effect(usize::from(line.source));
            step.ledger.add(j, by, Deed::Aid, heal + used);
        }
    }
    // Someone with a second life left does not fall for want of what comes before it.
    let again = memory.revives.iter().any(|unused| *unused > 0.0);
    for (unused, line) in memory.stasis.iter_mut().zip(&unit.defense.stasis) {
        let at = (line.below * max).min(before);
        if *unused <= 0.0 || *reached >= at {
            continue;
        }
        let ready = std::mem::take(unused);
        let kind = StateKind::Stasis as usize;
        let left = remaining(line.seconds, dt, before, *reached, at);
        state.kinds[kind] = state.kinds[kind].max(left);
        let gone = since(dt, before, *reached, at);
        state.owed += (gone - unacted).clamp(0.0, line.seconds);
        out.late = out.late.max(ready * gone / dt);
        state.stayed = 1.0 - ready;
        // Nothing past the line lands on someone already untouchable. Where it was not ready the
        // blow goes through, and what is past death goes to the others.
        let spared = ready * (at - *reached);
        if L::ACTIVE {
            let by = Source::Effect(usize::from(line.source));
            step.ledger.add(j, by, Deed::Mitigated, spared);
        }
        out.away = out.away.max(ready);
        let falls = *reached <= 0.0;
        if falls && !again {
            state.up *= ready;
        }
        out.passed += spared + (1.0 - ready) * (-*reached).max(0.0);
        let stays = (1.0 - ready) * reached.max(0.0);
        if falls {
            state.stayed = 0.0;
        } else if ready < 1.0 {
            state.shelter = ready * at;
        }
        *reached = ready * at + stays;
    }
    let mut floor = HELD * max;
    let kind = StateKind::Undying as usize;
    // By the part of the step it covers: a sliver of time left protects a sliver.
    let mut held = step.undying[j];
    if memory.undying > 0.0 && *reached <= floor {
        let ready = std::mem::take(&mut memory.undying);
        // With that second life, being there in some of the fights is that much of it in all.
        let part = if again { ready } else { 1.0 };
        let seconds = unit.defense.undying.0 * part;
        let under = since(dt, before, *reached, floor);
        // Where it was not ready this is the end. What is left above nothing, at most a sliver,
        // tells how far through the line it went.
        let falls = (part - ready) * (1.0 - *reached / floor.max(1.0e-9)).clamp(0.0, 1.0);
        out.passed += falls * (-*reached).max(0.0);
        out.away = out.away.max(falls);
        state.up *= 1.0 - falls;
        state.unspared = falls;
        floor *= 1.0 - falls;
        held = (seconds / under.max(1.0e-9)).min(1.0);
        // Damage spilled from others may still bring it back here within the step.
        step.undying[j] = held;
        state.kinds[kind] = state.kinds[kind].max(remaining(seconds, dt, before, *reached, floor));
    }
    // A lower floor the less of the step is covered, not a blend: it must hold however many
    // times the lines are looked at.
    if held > 0.0 && before > 0.0 {
        *reached = reached.max(floor.min(before) - (1.0 - held) * OUT_OF_REACH * max);
    }
    if *reached <= 0.0 && again {
        let (mut dead, mut back) = (1.0, 0.0);
        let after = since(dt, before, *reached, 0.0);
        for (unused, life) in memory.revives.iter_mut().zip(&unit.defense.revives) {
            // Where the lives before it were not ready, this one is asked for.
            let used = dead * *unused;
            if used <= 0.0 {
                continue;
            }
            *unused -= used;
            dead -= used;
            back += used * life.share * max;
            let stasis = &mut state.kinds[StateKind::Stasis as usize];
            *stasis = stasis.max((life.delay - after).max(0.0));
            state.owed += (after - unacted).clamp(0.0, life.delay);
        }
        (state.stayed, state.shelter) = (0.0, 0.0);
        state.up *= 1.0 - dead;
        state.pool += back / (max * (1.0 - dead)).max(1.0e-9);
        out.away = 1.0;
        out.passed -= *reached;
        *reached = back;
    }
    out
}
