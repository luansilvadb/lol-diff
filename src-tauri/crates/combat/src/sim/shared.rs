//! Two allies who own the same item: whoever just got what it does from one of them gets only part
//! of the next, be it help or harm. What a step gives is added up before anything is cut, so the
//! order in which the allies act changes nothing.

use super::constants::MAX_UNITS;
use super::harm::{self, Harm};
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
    /// How many uses they come from.
    pub times: f64,
}

/// Something that waits to know what else of its group the fighter got, and the uses it is worth.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Waiting {
    pub what: What,
    pub from: usize,
    pub to: usize,
    pub shared: Shared,
    pub uses: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum What {
    Gift(Gift),
    Harm(Harm),
}

/// Uses of a group that reached a fighter, by whom and until when they count.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Recent {
    group: u32,
    from: usize,
    until: f64,
    uses: f64,
}

/// Puts `part` of a gift where the settling of the step finds it.
pub(crate) fn give<L: Ledger>(step: &mut Step<L>, gift: &Gift, part: f64) {
    let inbox = &mut step.inbox[gift.to];
    inbox.heal[gift.local] += gift.heal * part;
    for (given, amount, weight) in [
        (&mut inbox.shield, gift.shield, gift.shield_weight),
        (&mut inbox.ward, gift.ward, gift.ward_weight),
    ] {
        if amount > 0.0 {
            given.add(gift.local, amount * part, weight / amount, gift.times);
        }
    }
    if L::ACTIVE {
        let all = (gift.heal + gift.shield + gift.ward) * part;
        step.ledger.add(gift.from, gift.by, Deed::Aid, all);
    }
}

/// Gives what waited, once everyone has acted. Together the givers do what the one of them that did
/// the most would have done alone, and of the rest only the share: whoever comes second within the
/// time adds only that, and two who keep it up take turns.
pub(crate) fn hand_out<L: Ledger>(step: &mut Step<L>) {
    if step.waiting.is_empty() {
        return;
    }
    let (now, dt) = (step.time, step.dt);
    let mut waiting = std::mem::take(step.waiting);
    for one in &waiting {
        let (to, group) = (one.to, one.shared.group);
        let mut given = [0.0; MAX_UNITS];
        for recent in &step.board.memory[to].recent {
            if recent.group == group {
                given[recent.from] += recent.uses * ramp(recent.until - now, -0.5 * dt, dt);
            }
        }
        let most = |given: &[f64; MAX_UNITS]| given.iter().copied().fold(0.0, f64::max);
        let before = most(&given);
        let mut new = 0.0;
        for other in waiting
            .iter()
            .filter(|w| w.to == to && w.shared.group == group)
        {
            given[other.from] += other.uses;
            new += other.uses;
        }
        let first = if new > 0.0 {
            ((most(&given) - before) / new).min(1.0)
        } else {
            0.0
        };
        let part = one.shared.share + (1.0 - one.shared.share) * first;
        match &one.what {
            What::Gift(gift) => give(step, gift, part),
            What::Harm(harm) => harm::give(step, (one.from, to), harm, part),
        }
    }
    for one in &waiting {
        let recent = &mut step.board.memory[one.to].recent;
        recent.retain(|r| r.until > now - dt);
        recent.push(Recent {
            group: one.shared.group,
            from: one.from,
            until: now + one.shared.seconds,
            uses: one.uses,
        });
    }
    // Kept for the next step, which then allocates nothing.
    waiting.clear();
    *step.waiting = waiting;
}
