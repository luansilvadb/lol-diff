//! What makes the next few hits on someone do less. It counts hits, unlike a shield, which counts
//! damage: many small ones go through it, and what nobody hits in time is lost.

use super::ledger::Ledger;
use super::pool::{Given, Pool};
use super::step::Step;
use super::tally::Tally;
use super::term::{Stood, Term};

/// The hits given, and the sum over them of what each does less.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hits {
    given: Given,
    less: f64,
}

impl Hits {
    pub fn add(&mut self, from: usize, (hits, less): (f64, f64), seconds: f64, times: f64) {
        self.given.add(from, hits, seconds, times);
        self.less += hits * less;
    }
}

/// The hits it is still good for, by who gave them, and the same sum.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Guard {
    hits: Pool,
    less: f64,
    term: Term,
}

impl Guard {
    /// Lets a step go by in which `new` ones came.
    fn pass(&mut self, new: &Hits, dt: f64) -> Stood {
        let stood = self.term.pass(self.hits.total(), &new.given, dt);
        self.hits.put(&new.given.by.by);
        self.less += new.less;
        stood
    }

    /// What is left of it once `part` is gone.
    fn keep(&mut self, part: f64) {
        self.hits.keep(part);
        self.less *= part;
    }
}

/// Takes off the damage of the step what guards keep, one given during it included, as with a
/// shield. Before life steal and before anyone takes damage for someone else.
pub(crate) fn spare<L: Ledger>(step: &mut Step<L>, tally: &mut Tally) {
    let (roster, dt) = (step.roster, step.dt);
    if !roster.guarded {
        return;
    }
    for j in 0..roster.units.len() {
        let inbox = &mut step.inbox[j];
        let guard = &mut step.board.state[j].guard;
        let stood = guard.pass(&inbox.guard, dt);
        let held = guard.hits.total();
        if held <= 0.0 {
            continue;
        }
        let less = guard.less / held;
        let foes = roster.foes(j);
        let local = roster.local(j);
        let landed = foes.map(|i| step.landed[i].attacks[local] + step.landed[i].abilities[local]);
        let hits: f64 = landed.sum();
        let incoming: f64 = inbox.damage.iter().sum();
        let met = held.min(hits * stood.share);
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
            for (giver, hits) in team.zip(guard.hits.by) {
                tally.prevented[giver] += spared * hits / held;
            }
            guard.keep(1.0 - met / held);
        }
        guard.keep(stood.stays);
    }
}
