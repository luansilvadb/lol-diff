//! Effects that go off on every n-th hit on the same enemy, or once enough was done to it: how far
//! each enemy is from the next one, and what stopped counting because it was too long ago.

use std::collections::VecDeque;

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::step::Step;

/// Seconds that no fight lasts: what is not regained is back after as many.
const NEVER: f64 = 1.0e6;

/// The hits that lead to the next one, on each enemy.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tries {
    count: [f64; MAX_SIDE],
    /// In how many of the fights the next one already went off.
    gone: [f64; MAX_SIDE],
    /// Seconds each enemy has left during which nothing counts on it.
    rest: [f64; MAX_SIDE],
    /// What is counted and between when and when it landed, oldest first.
    recent: VecDeque<(f64, f64, [f64; MAX_SIDE])>,
}

impl Tries {
    /// Forgets what came before `line`.
    fn forget(&mut self, line: f64) {
        while let Some((from, to, hits)) = self.recent.front_mut().filter(|old| old.0 < line) {
            // They landed evenly between the two.
            let part = ((line - *from) / (*to - *from)).min(1.0);
            let old = hits.map(|hits| hits * part);
            *from = line;
            hits.iter_mut().for_each(|hits| *hits *= 1.0 - part);
            if part >= 1.0 {
                self.recent.pop_front();
            }
            for (k, old) in old.into_iter().enumerate().filter(|(_, old)| *old > 0.0) {
                // Where it went off, those hits were used up, and only the others can grow old.
                let still = 1.0 - std::mem::take(&mut self.gone[k]);
                self.scale(k, still);
                self.count[k] = (self.count[k] - old * still).max(0.0);
            }
        }
    }

    fn scale(&mut self, k: usize, part: f64) {
        self.count[k] *= part;
        self.recent
            .iter_mut()
            .for_each(|(_, _, hits)| hits[k] *= part);
    }

    /// Adds `hits` on enemy `k`, evenly over a step of `dt`, and tells how many times that makes
    /// it go off, and how many of them still count.
    fn add(&mut self, k: usize, hits: f64, needed: Needed, dt: f64) -> (f64, f64) {
        let (each, every) = (dt / hits, needed.every);
        let (resting, count, before) = (self.rest[k], self.count[k], self.gone[k]);
        // It goes off over the last of them, as the ones before do nothing, and pauses from then.
        let pause = (needed.rest - 0.5 * each).max(0.0);
        let first = resting + (every - count) * each;
        let (whole, rest, count, new) = if first > dt {
            let new = (dt - resting).max(0.0) / each;
            (0.0, (resting - dt).max(0.0), count + new, new)
        } else {
            // Only the newest are left over.
            self.scale(k, 0.0);
            let turn = pause + every * each;
            let more = ((dt - first) / turn).floor();
            let since = dt - first - more * turn;
            let new = (since - pause).max(0.0) / each;
            (1.0 + more, (pause - since).max(0.0), new, new)
        };
        let gone = (count - (every - 1.0)).max(0.0);
        let gone = gone.max(if whole > 0.0 { 0.0 } else { before });
        (self.rest[k], self.count[k], self.gone[k]) = (rest, count, gone);
        (whole + gone - before, new)
    }

    /// Of the `times` it went off on enemy `k`, the last `over` had no use left to go off with: it
    /// stands where that ran out.
    fn hold_back(&mut self, k: usize, over: f64, every: f64) {
        let gone = (self.gone[k] - over).rem_euclid(1.0);
        self.rest[k] = 0.0;
        self.gone[k] = gone;
        self.count[k] = every - 1.0 + gone;
    }
}

/// How many of them it takes, the seconds they have to come within, and those that nothing counts
/// for after one. The first are not shortened by how many are in the fight, as whatever lasts is:
/// what one person does at once comes out over longer there too.
#[derive(Clone, Copy)]
pub(crate) struct Needed {
    pub every: f64,
    pub within: f64,
    pub rest: f64,
}

/// Counts `hits` on each enemy for effect `c` of fighter `i`, and tells how many times it goes off
/// on each.
pub(crate) fn count<L: Ledger>(
    step: &mut Step<L>,
    (i, c): (usize, usize),
    mut needed: Needed,
    mut hits: [f64; MAX_SIDE],
) -> [f64; MAX_SIDE] {
    let (now, dt, roster) = (step.time, step.dt, step.roster);
    let casts = &roster.units[i].casts;
    let clock = casts[c].trigger.as_ref();
    let mut ready = f64::INFINITY;
    needed.rest = needed.rest.max(0.0) / roster.stretch;
    if let Some(trigger) = clock.filter(|trigger| !trigger.uncapped) {
        // Nothing adds up while it is on cooldown.
        let clock = &casts[trigger.clock];
        // One that each enemy keeps holds its hits back by the pause on each, below.
        if !trigger.per_target {
            ready = step.board.memory[i].casts[trigger.clock].refill.at_hand();
        }
        let back = 1.0 / roster.regained(clock.recharge, clock.stored);
        needed.rest = needed.rest.max(back.min(NEVER));
    }
    let tries = &mut step.board.memory[i].casts[c].tries;
    if needed.within > 0.0 {
        tries.forget(now + dt - needed.within);
    }
    let mut done = [0.0; MAX_SIDE];
    for k in 0..MAX_SIDE {
        // Whom it went off on is told by its own pause when it is back, and while it goes off it
        // is there in the fights in which it has not yet.
        let waits = 1.0 - tries.gone[k];
        if tries.rest[k] <= 0.0 && ready < waits {
            hits[k] *= ready / waits;
        }
        if hits[k] > 0.0 {
            (done[k], hits[k]) = tries.add(k, hits[k], needed, dt);
        } else {
            tries.rest[k] = (tries.rest[k] - dt).max(0.0);
        }
    }
    let all: f64 = done.iter().sum();
    if all > ready {
        // On several at once it takes as many uses, and whom it is left waiting on waits.
        let part = ready / all;
        for (k, times) in done
            .iter_mut()
            .enumerate()
            .filter(|(_, times)| **times > 0.0)
        {
            tries.hold_back(k, *times * (1.0 - part), needed.every);
            *times *= part;
        }
    }
    if needed.within > 0.0 && hits.iter().any(|&hit| hit > 0.0) {
        tries.recent.push_back((now, now + dt, hits));
    }
    done
}
