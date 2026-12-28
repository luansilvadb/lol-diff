//! Damage taken that a cast keeps, and the health its own price takes, to give back once its time is
//! over.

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
    /// Health its own cost over time took: in this step, and in all that comes back.
    due: f64,
    price: f64,
}

/// What the inbox of `i` was charged since `before` was read is what cast `c` just took over time.
pub(crate) fn charged<L: Ledger>(step: &mut Step<L>, i: usize, c: usize, before: f64) {
    if step.roster.units[i].casts[c].drains_itself {
        step.board.memory[i].casts[c].gray.due += step.inbox[i].cost - before;
    }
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

/// `lost` is the health `i` lost to damage in this step, and `paid` what all its keys took of it.
pub(crate) fn keep<L: Ledger>(step: &mut Step<L>, i: usize, (lost, paid): (f64, f64)) {
    let unit = &step.roster.units[i];
    for c in unit.lingering.keeping.each() {
        let Some(rule) = unit.casts[c].gives_back else {
            continue;
        };
        let dt = step.dt;
        let gray = &mut step.board.memory[i].casts[c].gray;
        let due = std::mem::take(&mut gray.due).at_most(paid);
        if gray.left <= 0.0 {
            continue;
        }
        // Of this step, the part that still falls in the first seconds counts for the more.
        let early = ((rule.first_seconds - gray.age) / dt).clamp(0.0, 1.0);
        let share = rule.share + (rule.first - rule.share) * early;
        gray.kept += lost * share * covered(gray.left, dt);
        if rule.most > 0.0 {
            gray.kept = gray.kept.at_most(rule.most);
        }
        // The price comes back on top of the cap. <https://wiki.leagueoflegends.com/en-us/Locke>
        gray.price += due * share;
        gray.age += dt;
        gray.left -= dt;
        if gray.left <= 0.0 {
            let kept = std::mem::take(&mut gray.kept) + std::mem::take(&mut gray.price);
            give(step, i, kept * rule.back);
        }
    }
}
