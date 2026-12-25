//! Two allies who own the same protection: whoever just got it from one of them gets only a part
//! of the next. What a step gives is added up before anything is cut, so the order in which the
//! allies act changes nothing.

use super::ledger::{Deed, Ledger};
use super::smooth::ramp;
use super::step::Step;
use crate::input::Shared;
use crate::outcome::Source;

/// Health and shields on their way to one fighter.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Gift {
    pub from: usize,
    pub to: usize,
    pub by: Source,
    /// Who is credited with it, as the inbox counts.
    pub local: usize,
    pub heal: f64,
    pub shield: f64,
    pub ward: f64,
    /// Sums of amount times seconds.
    pub shield_weight: f64,
    pub ward_weight: f64,
}

/// A gift that waits to know what else of its group the fighter got, and the uses it is worth.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Waiting {
    pub gift: Gift,
    pub shared: Shared,
    pub uses: f64,
}

/// Uses of a group that reached a fighter, by whom and when.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Recent {
    group: u32,
    from: usize,
    at: f64,
    uses: f64,
}

/// Puts `part` of a gift where the settling of the step finds it.
pub(crate) fn give<L: Ledger>(step: &mut Step<L>, gift: &Gift, part: f64) {
    let inbox = &mut step.inbox[gift.to];
    inbox.heal[gift.local] += gift.heal * part;
    inbox.shield[gift.local] += gift.shield * part;
    inbox.shield_weight += gift.shield_weight * part;
    inbox.ward[gift.local] += gift.ward * part;
    inbox.ward_weight += gift.ward_weight * part;
    if L::ACTIVE {
        let all = (gift.heal + gift.shield + gift.ward) * part;
        step.ledger.add(gift.from, gift.by, Deed::Aid, all);
    }
}

/// Gives what waited, once everyone has acted: in full to whoever got nothing of the group from
/// someone else within its time, and by its share as far as it did. What one ally gives never
/// counts against itself, its cooldown being longer than that.
pub(crate) fn hand_out<L: Ledger>(step: &mut Step<L>) {
    if step.waiting.is_empty() {
        return;
    }
    let (now, dt) = (step.time, step.dt);
    let mut waiting = std::mem::take(step.waiting);
    for one in &waiting {
        let Waiting { gift, shared, uses } = one;
        let (to, from) = (gift.to, gift.from);
        let past = &step.board.memory[to].recent;
        let past = past
            .iter()
            .filter(|r| r.group == shared.group && r.from != from);
        let before = past.map(|r| r.uses * ramp(shared.seconds - (now - r.at), -0.5 * dt, dt));
        // Of two that come during the same step, each is the second one half of the time.
        let along = waiting
            .iter()
            .filter(|w| w.gift.to == to && w.shared.group == shared.group && w.gift.from != from);
        let already = before.sum::<f64>() + along.map(|w| 0.5 * w.uses).sum::<f64>();
        let part = if *uses > 0.0 {
            1.0 - (1.0 - shared.share) * already.min(1.0)
        } else {
            0.0
        };
        give(step, gift, part);
    }
    for one in &waiting {
        step.board.memory[one.gift.to].recent.push(Recent {
            group: one.shared.group,
            from: one.gift.from,
            at: now,
            uses: one.uses,
        });
    }
    // Kept for the next step, which then allocates nothing.
    waiting.clear();
    *step.waiting = waiting;
}
