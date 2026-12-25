//! What a hit leaves behind: control, slows, Grievous Wounds and shred.

use super::constants::MAX_SIDE;
use super::turn::{Step, Turn};
use crate::input::ControlKind;
use crate::model::cast::Cast;
use crate::rules::control::{resisted_slow, shortened};

/// The control and the slow of an ability on each enemy it landed on.
pub(crate) fn control(step: &mut Step, turn: &Turn, cast: &Cast, landed: &[f64; MAX_SIDE]) {
    for (k, hits) in landed.iter().enumerate().take(turn.foes.count) {
        if *hits <= 0.0 {
            continue;
        }
        let j = turn.foes.first + k;
        let stats = &step.roster.units[j].stats;
        if let Some((kind, seconds)) = cast.control {
            let lasts = match kind {
                ControlKind::Airborne => seconds,
                _ => shortened(seconds, stats.tenacity),
            } * hits;
            let inbox = &mut step.inbox[j];
            match kind {
                ControlKind::Stun | ControlKind::Airborne => inbox.stun += lasts,
                ControlKind::Root => inbox.root += lasts,
                ControlKind::Silence => inbox.silence += lasts,
            }
            step.control[turn.i] += lasts;
        }
        if let Some((share, seconds)) = cast.slow {
            slow(step, j, share, seconds, *hits);
        }
    }
}

/// Grievous Wounds, shred and on-hit slow of the attacker's effects, from any kind of hit.
pub(crate) fn mark(step: &mut Step, turn: &Turn, landed: &[f64; MAX_SIDE]) {
    let perks = &step.roster.units[turn.i].perks;
    for (k, hits) in landed.iter().enumerate().take(turn.foes.count) {
        if *hits <= 0.0 {
            continue;
        }
        let j = turn.foes.first + k;
        if perks.anti_heal_seconds > 0.0 {
            wound(step, j, perks.anti_heal_seconds, *hits);
        }
        if perks.shred_stacks > 0.0 {
            step.inbox[j].shred[turn.local] += hits;
        }
    }
}

pub(crate) fn wound(step: &mut Step, j: usize, seconds: f64, hits: f64) {
    let inbox = &mut step.inbox[j];
    inbox.wound_seconds += seconds * hits.min(1.0);
    inbox.wound_longest = inbox.wound_longest.max(seconds);
}

pub(crate) fn slow(step: &mut Step, j: usize, share: f64, seconds: f64, hits: f64) {
    let share = resisted_slow(share, step.roster.units[j].stats.slow_resist);
    let lasts = seconds * hits.min(1.0);
    let inbox = &mut step.inbox[j];
    inbox.slow_seconds += lasts;
    inbox.slow_weight += lasts * share;
    inbox.slow_longest = inbox.slow_longest.max(seconds);
}
