//! What a hit leaves behind: control, slows, Grievous Wounds and shred.

use super::constants::MAX_SIDE;
use super::ledger::{Deed, Ledger};
use super::smooth::Bounds;
use super::step::Step;
use crate::input::ControlKind;
use crate::model::aura::stacked;
use crate::outcome::Source;
use crate::rules::control::{resisted_slow, shortened};

/// Controls and slows of one source, `on[k]` times on enemy `k`, by `uses` of it: one that holds
/// three enemies, or in two ways at once, still did it once.
pub(crate) fn apply<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    controls: &[(ControlKind, f64)],
    slows: &[(f64, f64)],
    (on, uses): (&[f64; MAX_SIDE], f64),
    by: Source,
) {
    if controls.is_empty() && slows.is_empty() {
        return;
    }
    let aim = &step.aim[i];
    let strength = step.view[i].out;
    let holds = |(kind, _): &(ControlKind, f64)| {
        use ControlKind::{Airborne, Root, Stun};
        matches!(kind, Stun | Airborne | Root)
    };
    let mut reached = 0.0;
    for (k, &times) in on.iter().enumerate().take(aim.count) {
        let j = aim.first + k;
        let hits = times * strength * step.view[j].controllable;
        if hits <= 0.0 {
            continue;
        }
        let held = step.view[j].bonus.tenacity;
        let tenacity = stacked(step.roster.units[j].stats.tenacity, held);
        reached += times;
        for &(kind, seconds) in controls {
            let lasts = match kind {
                ControlKind::Airborne => seconds,
                _ => shortened(seconds, tenacity),
            } * hits;
            let inbox = &mut step.inbox[j];
            match kind {
                ControlKind::Stun => inbox.stun += lasts,
                ControlKind::Airborne => {
                    inbox.stun += lasts;
                    inbox.airborne += lasts;
                }
                ControlKind::Root => inbox.root += lasts,
                ControlKind::Silence => inbox.silence += lasts,
                ControlKind::Disarm => inbox.disarm += lasts,
                ControlKind::Ground => inbox.ground += lasts,
            }
            step.control[i] += lasts;
            if L::ACTIVE {
                step.ledger.add(i, by, Deed::Control, lasts);
            }
        }
        for &(share, seconds) in slows {
            slow(step, j, share, seconds, hits);
        }
    }
    let done = reached.at_most(uses);
    step.impaired[i] += done;
    if controls.iter().any(holds) {
        step.immobilized[i] += done;
    }
}

/// Grievous Wounds and shred of the attacker's effects, from any kind of hit.
pub(crate) fn mark<L: Ledger>(step: &mut Step<L>, i: usize, on: &[f64; MAX_SIDE]) {
    let offense = &step.roster.units[i].offense;
    let (wounds, shreds) = (offense.anti_heal, offense.most_shred());
    if wounds <= 0.0 && shreds <= 0.0 {
        return;
    }
    let aim = &step.aim[i];
    let local = step.roster.local(i);
    for (k, &hits) in on.iter().enumerate().take(aim.count) {
        if hits <= 0.0 {
            continue;
        }
        let j = aim.first + k;
        if wounds > 0.0 {
            wound(step, j, wounds, hits);
        }
        if shreds > 0.0 {
            step.inbox[j].shred[local] += hits;
        }
    }
}

pub(crate) fn wound<L: Ledger>(step: &mut Step<L>, j: usize, seconds: f64, hits: f64) {
    let inbox = &mut step.inbox[j];
    inbox.wound_seconds += seconds * hits.at_most(1.0);
    inbox.wound_longest = inbox.wound_longest.at_least(seconds);
}

pub(crate) fn slow<L: Ledger>(step: &mut Step<L>, j: usize, share: f64, seconds: f64, hits: f64) {
    let resist = step.roster.units[j].stats.slow_resist;
    let share = resisted_slow(share, stacked(resist, step.view[j].bonus.slow_resist));
    let lasts = seconds * hits.at_most(1.0);
    let inbox = &mut step.inbox[j];
    inbox.slow_seconds += lasts;
    inbox.slow_weight += lasts * share;
    inbox.slow_longest = inbox.slow_longest.at_least(seconds);
}
