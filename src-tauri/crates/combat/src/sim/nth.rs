//! Effects that go off on every n-th hit on the same enemy, or once enough was done to it: how far
//! each enemy is from the next one, and what stopped counting because it was too long ago.

use std::collections::VecDeque;

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::smooth::{covered, refreshed};
use super::step::Step;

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

    /// Adds `hits` on enemy `k` and tells how many times that makes `every`: over the last of
    /// them, as the ones before do nothing.
    fn add(&mut self, k: usize, hits: f64, every: f64) -> f64 {
        let count = self.count[k] + hits;
        let whole = (count / every).floor();
        let rest = count - whole * every;
        let gone = (rest - (every - 1.0)).max(0.0);
        let before = self.gone[k];
        if whole > 0.0 {
            // Only the newest are left over.
            self.scale(k, 0.0);
        }
        (self.count[k], self.gone[k]) = (rest, gone.max(if whole > 0.0 { 0.0 } else { before }));
        whole + self.gone[k] - before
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
    needed: Needed,
    mut hits: [f64; MAX_SIDE],
) -> [f64; MAX_SIDE] {
    let (now, dt) = (step.time, step.dt);
    let clock = step.roster.units[i].casts[c].trigger.as_ref();
    if let Some(trigger) = clock.filter(|trigger| !trigger.uncapped) {
        // Nothing adds up while it is on cooldown.
        let ready = step.board.memory[i].casts[trigger.clock].refill.at_hand();
        hits.iter_mut().for_each(|hit| *hit *= ready.min(1.0));
    }
    let tries = &mut step.board.memory[i].casts[c].tries;
    if needed.within > 0.0 {
        tries.forget(now + dt - needed.within);
    }
    let mut done = [0.0; MAX_SIDE];
    for k in 0..MAX_SIDE {
        let resting = tries.rest[k];
        hits[k] *= 1.0 - covered(resting, dt);
        tries.rest[k] = (resting - dt).max(0.0);
        if hits[k] > 0.0 {
            done[k] = tries.add(k, hits[k], needed.every);
            let rest = needed.rest.max(0.0) / step.roster.stretch;
            tries.rest[k] = refreshed(tries.rest[k], rest, done[k]);
            // Of a step that went past the last one, only what is left over still counts.
            hits[k] = hits[k].min(tries.count[k]);
        }
    }
    if needed.within > 0.0 && hits.iter().any(|&hit| hit > 0.0) {
        tries.recent.push_back((now, now + dt, hits));
    }
    done
}
