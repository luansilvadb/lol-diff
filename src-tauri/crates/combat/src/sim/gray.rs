//! Damage taken that a cast keeps, to give back as health once its time is over.

use super::heals::give;
use super::ledger::Ledger;
use super::smooth::{covered, refreshed, Bounds};
use super::step::Step;

/// What one cast is keeping.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Gray {
    /// Seconds still to go, and those gone since the latest use.
    left: f64,
    age: f64,
    kept: f64,
}

/// `uses` of cast `c` of `i` start keeping. Part of a use keeps for part of the time.
pub(crate) fn start<L: Ledger>(step: &mut Step<L>, i: usize, c: usize, uses: f64) {
    let Some(rule) = step.roster.units[i].casts[c].gives_back else {
        return;
    };
    if uses <= 0.0 {
        return;
    }
    let gray = &mut step.board.memory[i].casts[c].gray;
    gray.left = refreshed(gray.left, rule.seconds, uses.at_most(1.0), step.dt);
    gray.age = 0.0;
}

/// `lost` is the health `i` lost to damage in this step, and `paid` what its keys took of it.
pub(crate) fn keep<L: Ledger>(step: &mut Step<L>, i: usize, (lost, paid): (f64, f64)) {
    let unit = &step.roster.units[i];
    for c in unit.lingering.keeping.each() {
        let Some(rule) = unit.casts[c].gives_back else {
            continue;
        };
        let dt = step.dt;
        let gray = &mut step.board.memory[i].casts[c].gray;
        if gray.left <= 0.0 {
            continue;
        }
        // Of this step, the part that still falls in the first seconds counts for the more.
        let early = ((rule.first_seconds - gray.age) / dt).clamp(0.0, 1.0);
        let share = rule.share + (rule.first - rule.share) * early;
        let own = if unit.casts[c].drains_itself { paid } else { 0.0 };
        gray.kept += (lost + own) * share * covered(gray.left, dt);
        if rule.most > 0.0 {
            gray.kept = gray.kept.at_most(rule.most);
        }
        gray.age += dt;
        gray.left -= dt;
        if gray.left <= 0.0 {
            let back = std::mem::take(&mut gray.kept) * rule.back;
            give(step, i, back);
        }
    }
}
