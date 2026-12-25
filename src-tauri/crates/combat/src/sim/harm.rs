//! Damage of what allies share, held back until everyone has acted: only then is it known who else
//! did the same to that enemy.

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::shared::{Waiting, What};
use super::step::Step;
use crate::input::Shared;

/// What one fighter has aimed at one enemy so far.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Harm {
    damage: f64,
    attack: f64,
    magic: f64,
    stays: f64,
    blocked: f64,
}

/// What `i` has aimed at each enemy so far this step.
pub(crate) fn sent<L: Ledger>(step: &Step<L>, i: usize) -> [Harm; MAX_SIDE] {
    let local = step.roster.local(i);
    let mut sent = [Harm::default(); MAX_SIDE];
    for (sent, j) in sent.iter_mut().zip(step.roster.foes(i)) {
        let inbox = &step.inbox[j];
        *sent = Harm {
            damage: inbox.damage[local],
            attack: inbox.attack_damage[local],
            magic: inbox.magic,
            stays: inbox.stays,
            blocked: inbox.blocked,
        };
    }
    sent
}

/// Takes back what was aimed at the enemies since `before`, by a use that landed `on` them.
pub(crate) fn hold<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    shared: Shared,
    before: &[Harm; MAX_SIDE],
    on: &[f64; MAX_SIDE],
) {
    let now = sent(step, i);
    let uses: f64 = on.iter().sum();
    for (k, to) in step.roster.foes(i).enumerate() {
        let since = Harm {
            damage: now[k].damage - before[k].damage,
            attack: now[k].attack - before[k].attack,
            magic: now[k].magic - before[k].magic,
            stays: now[k].stays - before[k].stays,
            blocked: now[k].blocked - before[k].blocked,
        };
        if since.damage <= 0.0 {
            continue;
        }
        give(step, (i, to), &since, -1.0);
        // What only splashed on someone is still that use.
        let uses = if on[k] > 0.0 { on[k] } else { uses };
        step.waiting.push(Waiting {
            what: What::Harm(since),
            from: i,
            to,
            shared,
            uses,
        });
    }
}

/// Puts `part` of it on the enemy.
pub(crate) fn give<L: Ledger>(step: &mut Step<L>, (i, to): (usize, usize), harm: &Harm, part: f64) {
    let local = step.roster.local(i);
    let inbox = &mut step.inbox[to];
    inbox.damage[local] = (inbox.damage[local] + harm.damage * part).max(0.0);
    inbox.attack_damage[local] = (inbox.attack_damage[local] + harm.attack * part).max(0.0);
    inbox.magic = (inbox.magic + harm.magic * part).max(0.0);
    inbox.stays = (inbox.stays + harm.stays * part).max(0.0);
    inbox.blocked = (inbox.blocked + harm.blocked * part).max(0.0);
}
