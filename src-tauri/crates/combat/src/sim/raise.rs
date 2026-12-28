//! What stacks, boosts and cuts in force add to what a fighter is.

use super::board::Board;
use super::coef::{holds, Seen};
use super::lasting::pooled;
use super::mods::Mods;
use super::roster::Roster;
use super::smooth::{covered, ramp};
use super::view::View;
use crate::input::{Bonus, BoostStat, Condition};
use crate::model::modifier::{apply, ModStat};
use crate::model::offense::{Gains, Stack};

/// How much stacks filled up to this share count as being at their most.
fn full(share: f64) -> f64 {
    ramp(share, 0.9, 0.1)
}

/// `holds` for the effect at `source`. "At full stacks" speaks of those declared last before it:
/// a champion's own never wait for a rune's, nor an item's for the champion's.
pub(super) fn holds_of(when: Condition, source: usize, seen: &Seen) -> f64 {
    let ((roster, board, dt, _), (_, i)) = (seen.on, seen.by);
    let stacks = &roster.units[i].offense.stacks;
    let before = |stack: &Stack| usize::from(stack.source) < source;
    let own = stacks.iter().rposition(before);
    let Some(k) = own.filter(|_| when == Condition::StacksFull) else {
        return holds(when, seen);
    };
    let stack = &stacks[k];
    let middle = growing(board.memory[i].stacks[k].0, dt * stack.per_second, stack.max);
    full(middle / stack.max.max(f64::MIN_POSITIVE))
}

/// The average of what is at `now` and grows evenly by `more`, or until it is at `most`.
fn growing(now: f64, more: f64, most: f64) -> f64 {
    let room = most - now;
    if more <= room {
        now + 0.5 * more
    } else {
        most - 0.5 * room.max(0.0) * room.max(0.0) / more.max(1.0e-9)
    }
}

fn add(bonus: &mut Bonus, gains: &Gains, times: f64) {
    for &(stat, each) in gains {
        apply(bonus, stat, each * times);
    }
}

/// Adds to `view` what fighter `i` has stacked and what several put on it together.
pub(super) fn raise(view: &mut View, roster: &Roster, board: &Board, i: usize, dt: f64) {
    let (unit, memory, mods) = (&roster.units[i], &board.memory[i], board.mods.on(i));
    let bonus = &mut view.bonus;
    let (mut held, mut most) = (0.0, 0.0);
    for (stack, (now, _)) in unit.offense.stacks.iter().zip(&memory.stacks) {
        // What time alone will add counts as it comes, on average over the step.
        let middle = growing(*now, dt * stack.per_second, stack.max);
        add(bonus, &stack.each, middle);
        if stack.max > 0.0 {
            add(bonus, &stack.at_max, full(middle / stack.max));
        }
        // Damage "per stack" speaks of a count kept for it, not of one that gives stats of its own.
        if stack.each.is_empty() && stack.at_max.is_empty() {
            view.stacks += middle;
        }
        held += middle;
        most += stack.max;
    }
    view.full = if most > 0.0 { full(held / most) } else { 0.0 };
    for (stored, on) in unit.offense.stored.iter().zip(&memory.stored) {
        if !stored.at_max.is_empty() {
            let full = on.iter().map(|&s| ramp(s, stored.max - 1.0, 1.0));
            add(bonus, &stored.at_max, full.fold(0.0, f64::max));
        }
    }
    for pool in &roster.pools {
        let size = pooled(pool, roster, mods, dt);
        match pool.stat {
            BoostStat::AttackRange => view.range += size,
            stat => apply(bonus, stat, size),
        }
    }
}

/// What is on each of them for a while, in views with nothing in them yet.
pub(super) fn boost(views: &mut [View], roster: &Roster, mods: &Mods, dt: f64) {
    for (who, id, (left, size)) in mods.in_force() {
        let (view, modifier) = (&mut views[who], &roster.mods[id]);
        if left <= 0.0 || modifier.pooled {
            continue;
        }
        let size = size * covered(left, dt);
        match modifier.stat {
            ModStat::Stat(BoostStat::AttackRange) => view.range += size,
            ModStat::Stat(stat) => apply(&mut view.bonus, stat, size),
            ModStat::ArmorCut => view.armor_cut = view.armor_cut.max(size.min(1.0)),
            ModStat::MagicCut => view.magic_cut = view.magic_cut.max(size.min(1.0)),
            ModStat::ArmorStrip => view.armor_strip = view.armor_strip.max(size),
            ModStat::MagicStrip => view.magic_strip = view.magic_strip.max(size),
            ModStat::ShieldBreak => view.shield_break = view.shield_break.max(size),
            ModStat::Tag(_) => {}
        }
    }
}
