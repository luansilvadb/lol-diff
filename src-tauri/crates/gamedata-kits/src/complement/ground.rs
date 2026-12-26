//! Ground that hurts or slows whoever stands in it, which nobody does for as long as it is there.

use gamedata::kit::{Ability, ControlKind, Formula, Target, Timing};

use crate::formula::algebra;

/// Units an ordinary champion walks in a second, its first boots on.
const WALKS: f64 = 380.0;

/// The list has one value for all ranks, or one for each.
fn at(list: &[f64], rank: usize) -> f64 {
    list.get(rank).or(list.last()).copied().unwrap_or(0.0)
}

/// What slows whoever is in it, by rank: only its plain numbers, so that the time does not hang on
/// what the champion bought.
fn slowed(ability: &Ability) -> Vec<f64> {
    let slows = ability.controls.iter().filter(|control| control.kind == ControlKind::Slow && !control.conditional);
    let plain = |formula: &Formula| formula.terms.iter().find(|term| term.factors.is_empty()).map(|t| t.coef.clone());
    slows.filter_map(|slow| plain(slow.strength.as_ref()?)).next().unwrap_or_default()
}

/// Shortens what the area does over time to what it takes to walk across it, slowed by it all the way,
/// and its damage goes on for `after`. The fight is on the other side of it: hardly anyone stops hitting
/// to leave by the nearest edge, and nobody stands there to the end.
pub fn walked_out_of(ability: &mut Ability, after: f64) -> Result<(), String> {
    let width = ability.width.ok_or("nothing says how wide it is")?;
    let across = if ability.target == Target::Line { width } else { 2.0 * width };
    let slowed = slowed(ability);
    let shorten = |given: &Formula, after: f64| {
        let ranks = algebra::by_rank(given)?;
        let out = |rank| across / (WALKS * (1.0 - at(&slowed, rank).clamp(0.0, 0.9)));
        let count = ranks.len().max(slowed.len());
        Some(
            (0..count)
                .map(|rank| (at(&ranks, rank).min(out(rank) + after) * 100.0).round() / 100.0)
                .collect::<Vec<_>>(),
        )
    };
    let mut any = false;
    for hit in &mut ability.hits {
        let Timing::Every { interval, seconds: Some(seconds) } = &hit.timing else { continue };
        let Some(left) = shorten(seconds, after) else { continue };
        // All of it at once over that time: what is left of a second still hurts.
        let times = left.iter().map(|left| left / interval.max(0.1)).collect();
        hit.formula = algebra::mul(std::mem::take(&mut hit.formula), algebra::per_rank(times));
        hit.timing = Timing::Over(algebra::per_rank(left));
        any = true;
    }
    for control in ability.controls.iter_mut().filter(|control| !control.conditional) {
        if matches!(control.kind, ControlKind::Slow | ControlKind::Ground) {
            if let Some(left) = shorten(&control.duration, 0.0) {
                control.duration = algebra::per_rank(left);
                any = true;
            }
        }
    }
    any.then_some(()).ok_or_else(|| "nothing in it lasts".to_string())
}
