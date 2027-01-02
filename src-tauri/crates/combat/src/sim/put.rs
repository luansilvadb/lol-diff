//! One parcel from one unit to another: mana, heals, shields, costs, and what is only granted
//! once the whole step has been played (modifiers, states, cleanses, refunds).

use super::constants::MAX_SIDE;
use super::inbox::Grant;
use super::ledger::Ledger;
use super::shared::{give, Gift, Waiting, What};
use super::status::wound;
use super::step::Step;
use super::thrown;
use crate::model::amount::Amount;
use crate::model::parcel::Parcel;
use crate::outcome::Source;
use crate::rules::mitigation::multiplier;

/// One parcel from `i` to `to`, `times` over, `dealt` being the damage behind it, `spent` how much
/// of its shields finds them fighting and `found` the share of its heals there is a hit for.
pub(crate) fn put<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    to: usize,
    parcel: &Parcel,
    by: Source,
    (times, dealt, spent, found): (f64, f64, f64, f64),
) {
    let live = step.view[i].live();
    let missing = step.view[to].missing;
    let worth = |amount: &Amount| amount.on(amount.user(&live), to, missing);
    // Shields and heals are credited to the giver when it is on the same team.
    let friend = step.roster.side(i) == step.roster.side(to);
    let local = step.roster.local(if friend { i } else { to });
    if parcel.wound > 0.0 {
        wound(step, to, parcel.wound, times);
    }
    if parcel.heal.is_some() || !parcel.shields.is_empty() {
        let gift = Gift {
            from: i,
            to,
            by,
            local,
            ..Gift::default()
        };
        cover(step, parcel, gift, worth, (times, dealt, spent, found));
    }
    let inbox = &mut step.inbox[to];
    if !parcel.shields.is_empty() {
        inbox.shielded += times;
    }
    for guard in &parcel.guards {
        let (hits, less) = (guard.hits * times * spent, worth(&guard.less));
        inbox.guard.add(
            local,
            (hits, less, guard.at_most),
            guard.seconds,
            times * spent,
        );
    }
    if let Some(mana) = &parcel.mana {
        inbox.mana += worth(mana) * times;
    }
    for hit in &parcel.costs {
        let stats = &step.roster.units[to].stats;
        let through = match hit.kind {
            0 => multiplier(stats.armor),
            1 => multiplier(stats.magic_resist),
            _ => 1.0,
        };
        inbox.cost += worth(&hit.amount) * times * through;
    }
    if let Some(away) = &parcel.retreat {
        let length = worth(away) * times.min(1.0);
        for k in 0..step.roster.foes(to).len().min(MAX_SIDE) {
            step.dash[to][k] -= length;
        }
    }
    if !friend {
        let lengths = [&parcel.pull, &parcel.push].map(|by| by.as_deref().map_or(0.0, worth));
        thrown::onto(step, (i, to), parcel, lengths, times);
    }
    grant(step, to, parcel, worth, times);
}

/// What a heal or shield of `from` on `to` is multiplied by.
pub(crate) fn power<L: Ledger>(step: &Step<L>, from: usize, to: usize) -> f64 {
    let (giver, taker) = (&step.view[from], &step.view[to]);
    let units = &step.roster.units;
    let power =
        (1.0 + units[from].stats.heal_shield_power + giver.bonus.heal_shield_power) * giver.out;
    let welcome = 1.0 + units[to].stats.healing_received;
    power * (welcome + taker.bonus.healing_received).max(0.0)
}

/// Fills `gift` with the heals and shields of the parcel and sends it on its way.
fn cover<L: Ledger>(
    step: &mut Step<L>,
    parcel: &Parcel,
    mut gift: Gift,
    worth: impl Fn(&Amount) -> f64,
    (times, dealt, spent, found): (f64, f64, f64, f64),
) {
    let (from, to) = (gift.from, gift.to);
    let taker = &step.view[to];
    let power = power(step, from, to);
    let shields = power * (1.0 - taker.shield_break.clamp(0.0, 1.0));
    gift.times = times * spent;
    if let Some(heal) = &parcel.heal {
        // A share of what was dealt already is only of what found someone.
        gift.heal = (worth(heal) * times * found + heal.of_dealt * dealt) * power;
    }
    for (amount, seconds, magic_only) in &parcel.shields {
        let value = worth(amount) * times * shields * spent;
        if *magic_only {
            gift.ward += value;
            gift.ward_weight += value * seconds;
        } else {
            gift.shield += value;
            gift.shield_weight += value * seconds;
        }
    }
    match parcel.shared {
        Some((shared, per_use)) => step.waiting.push(Waiting {
            what: What::Gift(gift),
            from,
            to,
            shared,
            uses: times / per_use,
        }),
        None => give(step, &gift, 1.0),
    }
}

/// What waits for everyone to have acted.
fn grant<L: Ledger>(
    step: &mut Step<L>,
    to: usize,
    parcel: &Parcel,
    worth: impl Fn(&Amount) -> f64,
    times: f64,
) {
    for &id in &parcel.mods {
        let modifier = &step.roster.mods[usize::from(id)];
        let size = worth(&modifier.value) * modifier.sign;
        step.grants.push(Grant::Mod {
            to,
            id,
            size,
            times,
        });
    }
    if let Some(airborne) = parcel.cleanse {
        step.grants.push(Grant::Cleanse {
            to,
            airborne,
            times,
        });
    }
    for (abilities, share, amount) in &parcel.refunds {
        step.grants.push(Grant::Refund {
            to,
            abilities: *abilities,
            share: *share,
            amount: worth(amount),
            times,
        });
    }
    if parcel.clear_deferred {
        step.grants.push(Grant::ClearDeferred { to, times });
    }
    for &(kind, seconds) in &parcel.states {
        step.grants.push(Grant::State {
            to,
            kind,
            seconds,
            times,
        });
    }
}
