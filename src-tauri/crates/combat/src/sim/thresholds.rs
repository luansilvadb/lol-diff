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
    /// Whether the fighter left the fight's reach, and so takes no one's overkill from now on. It
    /// must not depend on passed being above zero: dying exactly at zero is dying too.
    pub away: bool,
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
    let (max, dt) = (unit.stats.health + step.board.state[j].extra, step.dt);
    let local = roster.local(j);
    let live = step.view[j].live();
    let power = 1.0 + unit.stats.heal_shield_power;
    let hit = step.inbox[j];
    // What it already did not do this step, for being about to leave.
    let unacted = (1.0 - step.view[j].lasts) * dt;
    let memory = &mut step.board.memory[j];
    let state: &mut State = &mut step.board.state[j];

    for (unused, line) in memory.lifelines.iter_mut().zip(&unit.defense.lifelines) {
        let at = line.below * max;
        if *unused <= 0.0 || *reached >= at {
            continue;
        }
        *unused = 0.0;
        let left = remaining(line.seconds, dt, before, *reached, at);
        let value = |amount: &crate::model::amount::Amount| {
            amount.on(amount.user(&live), j, 1.0 - line.below) * power
        };
        let (heal, shield) = (value(&line.heal), value(&line.shield));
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
    for (unused, &(source, below, seconds)) in memory.stasis.iter_mut().zip(&unit.defense.stasis) {
        let at = (below * max).min(before);
        if *unused <= 0.0 || *reached >= at {
            continue;
        }
        *unused = 0.0;
        let kind = StateKind::Stasis as usize;
        state.kinds[kind] = state.kinds[kind].max(remaining(seconds, dt, before, *reached, at));
        state.owed += (since(dt, before, *reached, at) - unacted).clamp(0.0, seconds);
        if L::ACTIVE {
            let by = Source::Effect(usize::from(source));
            step.ledger.add(j, by, Deed::Mitigated, at - *reached);
        }
        // Nothing past the line lands on someone already untouchable.
        out.away = true;
        out.passed += at - *reached;
        *reached = at;
    }
    let floor = HELD * max;
    let kind = StateKind::Undying as usize;
    // By the part of the step it covers: a sliver of time left protects a sliver.
    let mut held = step.view[j].undying;
    if memory.undying > 0.0 && *reached <= floor {
        held = 1.0;
        // Damage spilled from others may still bring it back here within the step.
        step.view[j].undying = 1.0;
        memory.undying = 0.0;
        let seconds = unit.defense.undying;
        state.kinds[kind] = state.kinds[kind].max(remaining(seconds, dt, before, *reached, floor));
    }
    // A lower floor the less of the step is covered, not a blend: it must hold however many
    // times the lines are looked at.
    if held > 0.0 && before > 0.0 {
        *reached = reached.max(floor.min(before) - (1.0 - held) * OUT_OF_REACH * max);
    }
    if let Some((_, share, delay)) = unit.defense.revive {
        if memory.revive > 0.0 && *reached <= 0.0 {
            memory.revive = 0.0;
            let stasis = StateKind::Stasis as usize;
            let gone = remaining(delay, dt, before, *reached, 0.0);
            state.kinds[stasis] = state.kinds[stasis].max(gone);
            state.owed += (since(dt, before, *reached, 0.0) - unacted).clamp(0.0, delay);
            out.away = true;
            out.passed -= *reached;
            *reached = share * max;
        }
    }
    out
}
