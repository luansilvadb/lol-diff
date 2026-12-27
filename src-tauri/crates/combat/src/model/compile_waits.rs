//! What a cast gives to its own side, and what whoever presses it waits or looks for.

use super::amount::{Amount, Live};
use super::cast::{Cast, Waits};
use super::payload::Payload;
use crate::input::{AllyPick, Channel, Condition, Event, Tag};
use crate::sim::constants::{MAX_CASTS, MAX_UNITS};

/// How many times one use delivers what it does at once.
pub(crate) fn shots(cast: &Cast) -> f64 {
    let shots = |c: Channel| c.per_second * c.seconds;
    cast.channel.map_or(1.0, shots).max(1.0)
}

pub(crate) fn aid(cast: &Cast) -> f64 {
    let calm = Live::default();
    let most = |amount: &Amount| {
        (0..MAX_UNITS)
            .map(|to| amount.typical(&calm, to))
            .fold(0.0, f64::max)
    };
    let parcels = cast.payload.friendly();
    let each: f64 = parcels
        .map(|p| {
            let shields: f64 = p.shields.iter().map(|(amount, _, _)| most(amount)).sum();
            p.heal.as_deref().map_or(0.0, most) + shields
        })
        .sum();
    each * shots(cast)
}

pub(crate) fn drains(payload: &Payload) -> bool {
    let mut friendly = payload.friendly();
    friendly.any(|p| p.heal.as_ref().is_some_and(|heal| heal.of_dealt != 0.0))
}

pub(crate) fn waits(cast: &Cast) -> Waits {
    let payload = &cast.payload;
    let friendly = || payload.friendly().filter(|parcel| !parcel.is_empty());
    if payload.harms() || friendly().next().is_none() {
        Waits::Foe
    } else if friendly().all(|p| p.only_cleanses()) {
        Waits::Controlled
    } else if friendly().any(|p| p.heal.is_some() || !p.shields.is_empty()) {
        Waits::Wound
    } else if friendly().any(|p| !p.states.is_empty()) {
        Waits::Threat
    } else {
        Waits::Fight
    }
}

/// Whether all it does is for someone else of the team: with none of them left nobody presses it.
pub(crate) fn only_for_others(cast: &Cast) -> bool {
    let theirs = |pick: AllyPick| pick != AllyPick::All && !pick.or_caster();
    let mut own = cast.payload.bundles().into_iter().flat_map(|b| &b.own);
    let own = own.any(|parcel| parcel.gives());
    let moves = cast.dash + cast.retreat > 0.0;
    let hits = cast.payload.harms() || cast.on_hit > 0.0 || cast.resets_attack;
    cast.pick.is_some_and(|allies| theirs(allies.pick)) && !own && !moves && !hits
}

/// A key that sets something off only on enemies with a tag looks for one of them.
pub(crate) fn seek(casts: &mut [Cast], keyed: usize) {
    let (keys, by_themselves) = casts.split_at_mut(keyed);
    for trigger in by_themselves
        .iter()
        .filter_map(|cast| cast.trigger.as_ref())
    {
        let (Event::Counted(counted), Some(tag)) = (trigger.event, tag(&trigger.when)) else {
            continue;
        };
        for (c, key) in keys.iter_mut().enumerate().take(MAX_CASTS) {
            if counted.abilities & (1 << c) != 0 {
                key.seeks = Some(tag);
            }
        }
    }
}

fn tag(when: &[Condition]) -> Option<Tag> {
    when.iter().find_map(|when| match when {
        Condition::Tagged { tag } => Some(*tag),
        _ => None,
    })
}
