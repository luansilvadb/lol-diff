//! What happens once, as health gets low. The moment health crosses the line is worked out inside
//! the step, so a hair more damage moves it by a hair and never switches a whole step on or off.

use super::dying::{revive, stasis, undying};
use super::ledger::{Deed, Ledger};
use super::pool::Pool;
use super::step::Step;
use crate::model::amount::Amount;
use crate::outcome::Source;

/// What crossing a line did to the damage still looking for a target.
#[derive(Clone, Copy, Default)]
pub(crate) struct Crossed {
    /// Damage aimed past a line that took the fighter out of reach, which goes to the others.
    pub passed: f64,
    /// In how many of the fights it left everyone's reach, and so takes no one's overkill from now
    /// on. It must not depend on passed being above zero: dying exactly at zero is dying too.
    pub away: f64,
    /// Share of the step it spent out of reach after that, to be back: having never fallen, or with
    /// a life still to come.
    pub late: f64,
    pub down: f64,
}

/// The health of one fighter on its way down, one line after the other.
pub(crate) struct Fall {
    pub dt: f64,
    /// Where it started the step, and where it has got to.
    pub before: f64,
    pub reached: f64,
    /// The bar over all the fights, of which there is less once it fell in some.
    pub max: f64,
    /// What it already did not do this step, for being about to leave.
    pub unacted: f64,
    /// Someone with a second life left does not fall for want of what comes before it.
    pub again: bool,
    /// What landed on it while it could not die, to no effect.
    pub shrugged: f64,
    pub out: Crossed,
}

/// How long someone is gone for, and what share that is of the step from there on: it may be back
/// before that is over.
#[derive(Clone, Copy)]
pub(crate) struct Away {
    pub seconds: f64,
    /// How many of them are in the second half of the step.
    pub second_half: f64,
    pub part: f64,
}

impl Fall {
    /// Seconds of the step left when health went through `line`.
    pub fn since(&self, line: f64) -> f64 {
        let all = (self.before - self.reached + self.shrugged).max(1.0e-12);
        // The last of its health went only after what it could shrug off.
        let idle = if line > 0.0 { 0.0 } else { self.shrugged };
        (1.0 - ((self.before - line + idle) / all).clamp(0.0, 1.0)) * self.dt
    }

    /// What someone who leaves at `line` for `seconds` misses of the step.
    pub fn away(&self, seconds: f64, line: f64) -> Away {
        let left = self.since(line);
        let gone = left.min(seconds);
        let half = 0.5 * self.dt;
        Away {
            seconds: gone,
            second_half: left.min(half) - (left - gone).min(half),
            part: if gone < left { gone / left } else { 1.0 },
        }
    }

    /// Seconds of a `lasting` effect that are left at the end of the step it began in like that.
    pub fn remaining(&self, lasting: f64, line: f64) -> f64 {
        (lasting - self.since(line)).max(0.0)
    }
}

/// Adjusts the health fighter `j` `reached` this step, having started it at `before`.
pub(crate) fn cross<L: Ledger>(
    step: &mut Step<L>,
    j: usize,
    before: f64,
    reached: &mut f64,
) -> Crossed {
    let state = &mut step.board.state[j];
    let revives = &step.board.memory[j].revives;
    let mut fall = Fall {
        dt: step.dt,
        before,
        reached: *reached,
        max: (step.roster.units[j].stats.health + state.extra) * state.up,
        unacted: (1.0 - step.view[j].lasts) * step.dt,
        again: revives.iter().any(|unused| *unused > 0.0),
        shrugged: step.shrugged[j],
        out: Crossed::default(),
    };
    if state.shelter > 0.0 && fall.reached <= state.shelter {
        // Whoever had no stasis ready is gone now, and only the ones in it are left.
        fall.out.passed += state.shelter - fall.reached;
        fall.out.away = 1.0;
        fall.reached = state.shelter;
        state.up *= 1.0 - state.stayed;
        (state.stayed, state.shelter) = (0.0, 0.0);
    } else {
        lifelines(step, j, &mut fall);
        stasis(step, j, &mut fall);
        undying(step, j, &mut fall);
        if fall.reached <= 0.0 && fall.again {
            revive(step, j, &mut fall);
        }
    }
    *reached = fall.reached;
    step.shrugged[j] = fall.shrugged;
    fall.out
}

/// Heals and shields that come by themselves under a line.
fn lifelines<L: Ledger>(step: &mut Step<L>, j: usize, fall: &mut Fall) {
    let unit = &step.roster.units[j];
    let (live, hit) = (step.view[j].live(), &step.inbox[j]);
    let state = &mut step.board.state[j];
    let power = (1.0 + unit.stats.heal_shield_power) * state.up;
    let unused = step.board.memory[j].lifelines.iter_mut();
    for (unused, line) in unused.zip(&unit.defense.lifelines) {
        let at = line.below * fall.max;
        if *unused <= 0.0 || fall.reached >= at {
            continue;
        }
        // Being there in some of the fights is worth that much of it in all of them.
        let there = std::mem::take(unused);
        let power = power * there;
        let left = fall.remaining(line.seconds, at);
        let value = |amount: &Amount| amount.on(amount.user(&live), j, 1.0 - line.below) * power;
        let (heal, shield) = (value(&line.heal), value(&line.shield));
        if shield > 0.0 {
            state.felt.shielded += there;
        }
        fall.reached += heal;
        // What the shield covers past the line is used at once, and the rest stands. One against
        // magic only covers the magic part of what crossed.
        let total: f64 = hit.damage.iter().sum();
        let covers = if line.magic_only && total > 0.0 {
            (hit.magic / total).min(1.0)
        } else {
            1.0
        };
        let used = (at - fall.reached).clamp(0.0, shield) * covers;
        fall.reached += used;
        state.pool += (heal + used) / fall.max.max(1.0e-9);
        let mut given = Pool::default();
        given.by[step.roster.local(j)] = shield - used;
        let shields = if line.magic_only {
            &mut state.wards
        } else {
            &mut state.shields
        };
        if left > 0.0 {
            shields.come(&given, there, left);
        }
        if L::ACTIVE {
            let by = Source::Effect(usize::from(line.source));
            step.ledger.add(j, by, Deed::Aid, heal + used);
        }
    }
}
