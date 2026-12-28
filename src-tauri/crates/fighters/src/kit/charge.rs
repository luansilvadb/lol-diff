//! Keys that do more the longer they are held. One that hits harder is let go at once here, and held
//! to its most where `hold` finds that worth more than what the champion would do meanwhile. One that
//! only holds longer or reaches farther is held as a usual player holds it.

use gamedata::kit::{Ability, Charge, Formula, Hit, Term, When};

use super::rank;
use crate::context::Ctx;
use crate::formula::number;
use crate::{guess, words};

/// Whether holding it makes it hit harder.
pub(super) fn grows_damage(ctx: &Ctx, sheet: &Ability, rank: u8) -> bool {
    let sum = |when: When| -> f64 {
        let dealt = sheet.hits.iter().filter(|hit| hit.when == when && damages(hit));
        dealt.map(|hit| number(ctx, &hit.formula, rank) * hit.count).sum()
    };
    let least = sum(When::Always);
    held(sheet).is_some() && least > 0.0 && sum(When::AtBest) > least
}

/// The key as a usual player holds it, when nothing it deals grows by that.
pub(super) fn usual(ctx: &Ctx, sheet: &Ability, rank: u8) -> Option<Ability> {
    let sheet = &*rank::reaching(sheet, rank);
    let charge = held(sheet).filter(|_| !grows_damage(ctx, sheet, rank))?;
    Some(held_for(ctx, sheet, rank, charge, guess::CHARGE_HELD))
}

/// The key held until it does its most.
pub(super) fn full(ctx: &Ctx, sheet: &Ability, rank: u8) -> Option<Ability> {
    let sheet = &*rank::reaching(sheet, rank);
    let mut full = held_for(ctx, sheet, rank, held(sheet)?, 1.0);
    full.hits.retain(|hit| hit.when != When::Always || !damages(hit));
    for hit in full.hits.iter_mut().filter(|hit| hit.when == When::AtBest && damages(hit)) {
        hit.when = When::Always;
    }
    Some(full)
}

/// Seconds of its cast during which the champion walks and nobody sees where it will go.
pub(super) fn unseen(held: Option<&Ability>) -> f64 {
    held.and_then(|held| held.charge).filter(|charge| charge.walks).map_or(0.0, |charge| charge.seconds)
}

/// Seconds of its cast it stands still for, aim set.
pub(super) fn rooted(held: Option<&Ability>) -> f64 {
    held.and_then(|held| held.charge).filter(|charge| !charge.walks).map_or(0.0, |charge| charge.seconds)
}

fn held(sheet: &Ability) -> Option<Charge> {
    sheet.charge.filter(|charge| charge.seconds > 0.0)
}

fn damages(hit: &Hit) -> bool {
    words::damage(hit.kind).is_some()
}

/// Held for that share of the time to its most: what grows with it has grown by that share.
fn held_for(ctx: &Ctx, sheet: &Ability, rank: u8, charge: Charge, share: f64) -> Ability {
    let seconds = share * charge.seconds;
    let mut held = sheet.clone();
    held.cast_time += seconds;
    // What is had for as long as the key is cast is had while it is held, too.
    let holding = |lasts: &Formula| sheet.cast_time > 0.0 && (number(ctx, lasts, rank) - sheet.cast_time).abs() < 1e-6;
    let lasting = held.boosts.iter_mut().filter_map(|boost| boost.duration.as_mut());
    for lasts in lasting.chain(held.states.iter_mut().filter_map(|state| state.seconds.as_mut())) {
        if holding(lasts) {
            *lasts = flat(sheet.cast_time + seconds);
        }
    }
    // Those that say how long they can get, which only some of them hold anyone without.
    for control in &mut held.controls {
        if let Some(longest) = control.longest.take() {
            let least = number(ctx, &control.duration, rank);
            control.duration = flat(least + share * (number(ctx, &longest, rank) - least));
            control.conditional = false;
        }
    }
    // The reach and the dash each go that share of the way to the farthest, and never back.
    if let Some(far) = charge.reach {
        let grown = |near: f64| near + share * (far - near).max(0.0);
        held.range = Some(grown(sheet.range.unwrap_or(0.0))).filter(|range| *range > 0.0);
        if let Some(dash) = &mut held.dash {
            dash.distance = dash.distance.map(grown);
        }
    }
    held.charge = Some(Charge { seconds, ..charge });
    held
}

fn flat(value: f64) -> Formula {
    let term = Term { coef: vec![value], level: Vec::new(), factors: Vec::new() };
    Formula { terms: vec![term], ..Formula::default() }
}
