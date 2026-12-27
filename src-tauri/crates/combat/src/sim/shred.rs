//! Stacks that take a share of someone's resistances. They sit on the target, so two owners of the
//! same item fill one pile instead of having one each.

use super::constants::{MAX_SIDE, MAX_UNITS};
use super::ledger::{Deed, Ledger};
use super::roster::Roster;
use super::state::State;
use super::step::Step;
use crate::model::offense::Shred;
use crate::outcome::Source;
use crate::rules::mitigation::multiplier;

/// `shred` with the stacks standing on `j`, `m` being its owner, and the share of them that are
/// its. A pile takes as much as the strongest of those who add to it.
fn standing(
    roster: &Roster,
    hits: &[f64; MAX_SIDE],
    (j, m): (usize, usize),
    mut shred: Shred,
) -> (Shred, f64, f64) {
    let own = hits[roster.local(m)].min(shred.max);
    if shred.group.is_none() {
        return (shred, own, 1.0);
    }
    let mut all = 0.0;
    for m in roster.foes(j) {
        let same = roster.units[m].offense.shreds.iter();
        for other in same.filter(|other| other.group == shred.group) {
            all += hits[roster.local(m)].min(other.max);
            shred.armor = shred.armor.max(other.armor);
            shred.magic = shred.magic.max(other.magic);
            shred.max = shred.max.max(other.max);
        }
    }
    let part = if all > 0.0 { own / all } else { 0.0 };
    (shred, all.min(shred.max), part)
}

/// Whether someone before `m` in its team has it too: a pile counts once.
fn counted(roster: &Roster, m: usize, group: Option<u32>) -> bool {
    let before = roster.team(roster.side(m)).take_while(|&other| other != m);
    group.is_some()
        && before.into_iter().any(|other| {
            let shreds = &roster.units[other].offense.shreds;
            shreds.iter().any(|shred| shred.group == group)
        })
}

/// Share of the armor and magic resistance left on `j` after the stacks on it.
pub(crate) fn shredded(roster: &Roster, state: &[State; MAX_UNITS], j: usize) -> (f64, f64) {
    let mut left = (1.0, 1.0);
    for m in roster.foes(j) {
        for &shred in &roster.units[m].offense.shreds {
            if counted(roster, m, shred.group) {
                continue;
            }
            let (shred, stacks, _) = standing(roster, &state[j].shred.left, (j, m), shred);
            left.0 *= 1.0 - (shred.armor * stacks).min(1.0);
            left.1 *= 1.0 - (shred.magic * stacks).min(1.0);
        }
    }
    left
}

/// Credits to the attacker's own stacks the part of the damage they added, and returns it.
pub(crate) fn explain<L: Ledger>(
    step: &mut Step<L>,
    (i, j): (usize, usize),
    kind: usize,
    raw: f64,
    dealt: f64,
) -> f64 {
    let roster = step.roster;
    let stats = &roster.units[j].stats;
    let resist = [stats.armor, stats.magic_resist, 0.0][kind];
    let mut all = 0.0;
    if raw <= 0.0 {
        return all;
    }
    for &shred in &roster.units[i].offense.shreds {
        let (shred, stacks, own) = standing(roster, &step.board.state[j].shred.left, (j, i), shred);
        let cut = [shred.armor, shred.magic, 0.0][kind];
        if cut <= 0.0 {
            continue;
        }
        let left = (1.0 - cut * stacks * own).max(0.0);
        let part = dealt * (1.0 - multiplier(resist) / multiplier(resist * left)).max(0.0);
        let source = Source::Effect(usize::from(shred.source));
        step.ledger.add(i, source, Deed::Damage, part);
        all += part;
    }
    all
}
