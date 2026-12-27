//! Keys that do more the longer they are held.

use gamedata::kit::{Ability, Hit, When};

use super::cast::targets;
use crate::context::Ctx;
use crate::formula::number;
use crate::words;

/// The key held until it does its most, when a second of that is worth more than one of attacks; let
/// go at once otherwise. What it does grows evenly, so nothing in between is better.
pub(super) fn held(ctx: &Ctx, sheet: &Ability, rank: u8) -> Option<Ability> {
    let seconds = sheet.charge.map(|charge| charge.seconds).filter(|seconds| *seconds > 0.0)?;
    let sum = |when: When| -> f64 {
        let dealt = sheet.hits.iter().filter(|hit| hit.when == when && damages(hit));
        dealt.map(|hit| number(ctx, &hit.formula, rank) * hit.count).sum()
    };
    let (least, most) = (sum(When::Always), sum(When::AtBest));
    if least <= 0.0 || most <= least {
        return None;
    }
    let stats = ctx.stats();
    let attack = stats.base_attack_damage + stats.bonus_attack_damage;
    let attacks = stats.attack_speed * attack * (1.0 + stats.crit_chance * (stats.crit_damage - 1.0));
    let reached = if ctx.who.alone { 1.0 } else { targets(sheet.target).unwrap_or(1.0) };
    ((most - least) * reached / seconds > attacks).then(|| at_its_most(sheet, seconds))
}

/// Seconds of its cast during which the champion walks and nobody sees where it will go.
pub(super) fn unseen(held: Option<&Ability>) -> f64 {
    let charge = held.and_then(|held| held.charge).filter(|charge| charge.walks);
    charge.map_or(0.0, |charge| charge.seconds)
}

fn damages(hit: &Hit) -> bool {
    words::damage(hit.kind).is_some()
}

fn at_its_most(sheet: &Ability, seconds: f64) -> Ability {
    let mut held = sheet.clone();
    held.cast_time += seconds;
    held.hits.retain(|hit| hit.when != When::Always || !damages(hit));
    for hit in held.hits.iter_mut().filter(|hit| hit.when == When::AtBest && damages(hit)) {
        hit.when = When::Always;
    }
    // Those that say how long they can get, which only some of them hold anyone without.
    for control in &mut held.controls {
        if let Some(longest) = control.longest.take() {
            (control.duration, control.conditional) = (longest, false);
        }
    }
    held
}
