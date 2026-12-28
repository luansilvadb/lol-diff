//! Healing that follows the damage behind it: of the abilities alone, of stacks held and of what
//! burns.

use super::constants::MAX_SIDE;
use super::events::Events;
use super::ledger::{Deed, Ledger};
use super::smooth::{covered, refreshed, Bounds};
use super::step::Step;
use crate::model::payload::Hit;
use crate::outcome::Source;

/// What the damage of one fighter in the step heals it by, beside what basic attacks dealt.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Abilities {
    /// All the damage of the abilities.
    pub dealt: f64,
    /// The physical damage that applies life steal, at the share each ability applies it.
    pub stolen: f64,
}

/// Heals `i` for `amount`, as much of it as whatever it has on itself lets through.
pub(crate) fn give<L: Ledger>(step: &mut Step<L>, i: usize, amount: f64) {
    if amount <= 0.0 {
        return;
    }
    let welcome = 1.0 + step.roster.units[i].stats.healing_received;
    let heal = amount * (welcome + step.view[i].bonus.healing_received).at_least(0.0);
    step.inbox[i].heal[step.roster.local(i)] += heal;
    if L::ACTIVE {
        step.ledger.add(i, Source::Sustain, Deed::Aid, heal);
    }
}

/// What the abilities of `i` alone heal it by.
pub(crate) fn drained<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    step.roster.units[i].offense.mending.abilities * step.abilities[i].dealt
}

/// `held[k]` seconds of the stacks of `hits` on enemy `k` healed their share of them.
pub(crate) fn stacks<L: Ledger>(step: &mut Step<L>, i: usize, hits: &[Hit], held: &[f64; MAX_SIDE]) {
    let share = step.roster.units[i].offense.mending.stacks;
    if share <= 0.0 {
        return;
    }
    let live = step.view[i].live();
    let aim = &step.aim[i];
    let mut dealt = 0.0;
    for hit in hits {
        let user = hit.amount.user(&live);
        for (k, &seconds) in held.iter().enumerate().take(aim.count) {
            if seconds > 0.0 {
                let j = aim.first + k;
                dealt += hit.amount.on(user, j, step.view[j].missing) * seconds;
            }
        }
    }
    give(step, i, share * dealt);
}

/// Each enemy that what was set off still burns heals its share of `each`.
pub(crate) fn burning<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (b, warming) in roster.units[i].offense.mending.burning.iter().enumerate() {
        let applied = events.each(warming.applied);
        let left = &mut step.board.memory[i].warming[b];
        let mut on = [0.0; MAX_SIDE];
        for ((left, on), hits) in left.iter_mut().zip(&mut on).zip(applied) {
            *left = refreshed(*left, warming.seconds, hits, step.dt);
            *on = covered(*left, step.dt) * step.dt;
            *left = (*left - step.dt).max(0.0);
        }
        step.caught(i, &mut on);
        let first = on.iter().fold(0.0, |most: f64, &one| most.max(one));
        let others = on.iter().sum::<f64>() - first;
        let seconds = first + warming.further * others;
        if seconds > 0.0 {
            let live = step.view[i].live();
            let user = warming.each.user(&live);
            let each = warming.each.on(user, i, step.view[i].missing);
            give(step, i, each * seconds);
        }
    }
}
