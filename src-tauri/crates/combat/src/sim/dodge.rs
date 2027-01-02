//! Walking out of what is aimed: how much of a skill shot lands.

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::smooth::{covered, Bounds};
use super::step::Step;

/// Keeps what share of the `aimed` uses of slot `c` found nobody, where its heals come from hitting:
/// walked out of, or stopped on the way, as its damage is.
pub(crate) fn missed<L: Ledger>(step: &mut Step<L>, (i, c): (usize, usize), aimed: f64, on: &[f64; MAX_SIDE]) {
    if step.roster.units[i].casts[c].heals_on_hit {
        let found: f64 = on.iter().sum();
        let share = if aimed > 0.0 { (found / aimed).at_most(1.0) } else { 0.0 };
        step.board.memory[i].casts[c].missed = 1.0 - share;
    }
}

/// Takes off `on` what each enemy walks out of between the start of slot `c` and its arrival, for
/// `uses` of it. A target that covers the room it has in that time is missed half of the time; one
/// that stands still, held or not, is always hit.
pub(crate) fn dodge<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    uses: f64,
    on: &mut [f64; MAX_SIDE],
) {
    let Some(shot) = &step.roster.units[i].casts[c].shot else {
        return;
    };
    let (aim, dt) = (&step.aim[i], step.dt);
    let dodging = step.roster.tuning.dodging / shot.room;
    let memory = &mut step.board.memory[i].casts[c];
    for (k, hit) in on.iter_mut().enumerate().take(aim.count) {
        let them = &step.view[aim.first + k];
        // One use comes out over several steps. What its first part holds must not help the rest
        // of the same shot to land.
        let speed = (them.speed + them.pace * covered(memory.hold[k], dt)).at_most(them.pace);
        let walked = dodging * speed * (shot.delay + aim.distance[k] * shot.per_unit);
        *hit /= 1.0 + walked * walked;
        memory.holding[k] += *hit * uses * shot.holds;
    }
}
