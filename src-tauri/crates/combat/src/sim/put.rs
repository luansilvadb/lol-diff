//! One parcel from one unit to another: mana, heals, shields, costs, and what is only granted
//! once the whole step has been played (modifiers, states, cleanses, refunds).

use super::constants::MAX_SIDE;
use super::inbox::Grant;
use super::ledger::Ledger;
use super::shared::{give, Gift, Waiting, What};
use super::status::wound;
use super::step::Step;
use crate::model::parcel::Parcel;
use crate::outcome::Source;
use crate::rules::mitigation::multiplier;

/// One parcel from `i` to `to`, `times` over, `dealt` being the damage behind it and `spent` how
/// much of its shields finds them fighting.
pub(crate) fn put<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    to: usize,
    parcel: &Parcel,
    by: Source,
    (times, dealt, spent): (f64, f64, f64),
) {
    let view = &step.view[i];
    let live = view.live();
    let power = (1.0 + step.roster.units[i].stats.heal_shield_power + view.bonus.heal_shield_power)
        * view.out;
    let missing = step.view[to].missing;
    // Shields and heals are credited to the giver when it is on the same team.
    let friend = step.roster.side(i) == step.roster.side(to);
    let local = step.roster.local(if friend { i } else { to });
    let welcome = 1.0 + step.roster.units[to].stats.healing_received;
    let power = power * (welcome + step.view[to].bonus.healing_received).max(0.0);
    let shields = power * (1.0 - step.view[to].shield_break.clamp(0.0, 1.0));
    if parcel.wound > 0.0 {
        wound(step, to, parcel.wound, times);
    }
    if parcel.heal.is_some() || !parcel.shields.is_empty() {
        let mut gift = Gift {
            from: i,
            to,
            by,
            local,
            ..Gift::default()
        };
        if let Some(heal) = &parcel.heal {
            let amount = heal.on(heal.user(&live), to, missing) * times + heal.of_dealt * dealt;
            gift.heal = amount * power;
        }
        for (amount, seconds, magic_only) in &parcel.shields {
            let value = amount.on(amount.user(&live), to, missing) * times * shields * spent;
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
                from: i,
                to,
                shared,
                uses: times / per_use,
            }),
            None => give(step, &gift, 1.0),
        }
    }
    let inbox = &mut step.inbox[to];
    if !parcel.shields.is_empty() {
        inbox.shielded += times;
    }
    for guard in &parcel.guards {
        let less = guard.less.on(guard.less.user(&live), to, missing);
        inbox
            .guard
            .add(local, guard.hits * times, less, guard.seconds);
    }
    if let Some(mana) = &parcel.mana {
        inbox.mana += mana.on(mana.user(&live), to, missing) * times;
    }
    for hit in &parcel.costs {
        let stats = &step.roster.units[to].stats;
        let through = match hit.kind {
            0 => multiplier(stats.armor),
            1 => multiplier(stats.magic_resist),
            _ => 1.0,
        };
        let amount = hit.amount.on(hit.amount.user(&live), to, missing);
        inbox.cost += amount * times * through;
    }
    for &id in &parcel.mods {
        let modifier = &step.roster.mods[usize::from(id)];
        let size = modifier.value.on(modifier.value.user(&live), to, missing);
        step.grants.push(Grant::Mod {
            to,
            id,
            size: size * modifier.sign,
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
            amount: amount.on(amount.user(&live), to, missing),
            times,
        });
    }
    if let Some(away) = &parcel.retreat {
        let length = away.on(away.user(&live), to, missing) * times.min(1.0);
        for k in 0..step.roster.foes(to).len().min(MAX_SIDE) {
            step.dash[to][k] -= length;
        }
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
