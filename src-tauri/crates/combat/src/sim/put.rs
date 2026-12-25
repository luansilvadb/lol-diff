//! One parcel from one unit to another: mana, heals, shields, costs, and what is only granted
//! once the whole step has been played (modifiers, states, cleanses, refunds).

use super::constants::MAX_SIDE;
use super::inbox::Grant;
use super::ledger::{Deed, Ledger};
use super::status::wound;
use super::step::Step;
use crate::model::parcel::Parcel;
use crate::outcome::Source;
use crate::rules::mitigation::multiplier;

/// One parcel from `i` to `to`, `times` over, `dealt` being the damage behind it.
pub(crate) fn put<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    to: usize,
    parcel: &Parcel,
    by: Source,
    (times, dealt): (f64, f64),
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
    if friend && to != i && (parcel.heal.is_some() || !parcel.shields.is_empty()) {
        step.supported[i] += times;
    }
    if parcel.wound > 0.0 {
        wound(step, to, parcel.wound, times);
    }
    let inbox = &mut step.inbox[to];
    if let Some(mana) = &parcel.mana {
        inbox.mana += mana.on(mana.user(&live), to, missing) * times;
    }
    if let Some(heal) = &parcel.heal {
        let amount = heal.on(heal.user(&live), to, missing) * times + heal.of_dealt * dealt;
        inbox.heal[local] += amount * power;
        if L::ACTIVE {
            step.ledger.add(i, by, Deed::Aid, amount * power);
        }
    }
    for (amount, seconds, magic_only) in &parcel.shields {
        let value = amount.on(amount.user(&live), to, missing) * times * shields;
        if L::ACTIVE {
            step.ledger.add(i, by, Deed::Aid, value);
        }
        if *magic_only {
            inbox.ward[local] += value;
            inbox.ward_weight += value * seconds;
        } else {
            inbox.shield[local] += value;
            inbox.shield_weight += value * seconds;
        }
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
