//! What makes the next few hits on someone do less. It counts hits, unlike a shield, which counts
//! damage: many small ones go through it, and what nobody hits in time is lost.

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::smooth::covered;
use super::step::Step;
use super::tally::Tally;

/// The hits it is still good for, by who gave them, and what each of them does less.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Guard {
    hits: [f64; MAX_SIDE],
    /// Sums over `hits` of what each does less and of the seconds it is good for.
    less: f64,
    seconds: f64,
}

impl Guard {
    pub fn add(&mut self, from: usize, hits: f64, less: f64, seconds: f64) {
        self.hits[from] += hits;
        self.less += hits * less;
        self.seconds += hits * seconds;
    }

    fn total(&self) -> f64 {
        self.hits.iter().sum()
    }

    /// What is left of it once `part` is gone.
    fn keep(&mut self, part: f64) {
        self.hits.iter_mut().for_each(|hits| *hits *= part);
        self.less *= part;
        self.seconds *= part;
    }
}

/// Takes off the damage of the step what guards keep, one given during it included, as with a
/// shield. Before life steal and before anyone takes damage for someone else.
pub(crate) fn spare<L: Ledger>(step: &mut Step<L>, tally: &mut Tally) {
    let roster = step.roster;
    if !roster.guarded {
        return;
    }
    for j in 0..roster.units.len() {
        let inbox = &mut step.inbox[j];
        let guard = &mut step.board.state[j].guard;
        let new = inbox.guard;
        for (held, hits) in guard.hits.iter_mut().zip(new.hits) {
            *held += hits;
        }
        guard.less += new.less;
        guard.seconds += new.seconds;
        let held = guard.total();
        if held <= 0.0 {
            continue;
        }
        let (less, left) = (guard.less / held, guard.seconds / held);
        let foes = roster.foes(j);
        let local = roster.local(j);
        let landed = foes.map(|i| step.landed[i].attacks[local] + step.landed[i].abilities[local]);
        let hits: f64 = landed.sum();
        let incoming: f64 = inbox.damage.iter().sum();
        let met = held.min(hits * covered(left, step.dt));
        if met > 0.0 && incoming > 0.0 {
            // No hit does less than nothing.
            let spared = met * less.min(incoming / hits);
            let kept = 1.0 - spared / incoming;
            inbox.damage.iter_mut().for_each(|damage| *damage *= kept);
            let attacks = &mut inbox.attack_damage;
            attacks.iter_mut().for_each(|damage| *damage *= kept);
            inbox.magic *= kept;
            inbox.stays *= kept;
            let team = roster.team(roster.side(j));
            for (giver, hits) in team.zip(guard.hits) {
                tally.prevented[giver] += spared * hits / held;
            }
            guard.keep(1.0 - met / held);
        }
        let still = left - step.dt;
        if still > 0.0 {
            guard.seconds = guard.total() * still;
        } else {
            *guard = Guard::default();
        }
    }
}
