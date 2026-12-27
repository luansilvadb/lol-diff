//! Whom an ability gets to: the room to walk out of a shot, and the area of an aid for everyone.

use super::cast::{Allies, Shot, Zone};
use super::payload::Payload;
use super::sanitize::{number, positive};
use crate::input::{
    Ability, AllyPick, Condition, ControlKind, Effect, Fighter, PacketEffect, Shape, StateKind,
};
use crate::sim::constants::WINDOW;

/// Width assumed of a skill shot whose own is not known, and the body it has to touch.
const USUAL_WIDTH: f64 = 120.0;
const BODY: f64 = 65.0;

/// Whether there is time and room to walk out of it.
pub(crate) fn walkable(ability: &Ability) -> bool {
    let area = matches!(ability.shape, Shape::Area { .. });
    ability.aimed || (area && positive(ability.lands_after) > 0.0)
}

/// Whom an aid for everyone gets to: its radius is the width, around where it is put down, or the
/// range when that is all that is known. A line has a width of its own that says nothing of this.
pub(crate) fn zone(ability: &Ability, pick: AllyPick) -> Option<Zone> {
    if !matches!(pick, AllyPick::All | AllyPick::Others) {
        return None;
    }
    let (width, range) = (positive(ability.width), positive(ability.range));
    let (radius, range) = match (width > 0.0 && !ability.aimed, range > 0.0) {
        (true, placed) => (width, placed.then_some(range)),
        (false, true) => (range, None),
        (false, false) => return None,
    };
    Some(Zone {
        radius,
        range,
        delay: positive(ability.lands_after),
    })
}

/// How near an enemy has to be to touch the fighter while it is shrouded: the widest it can make.
pub(crate) fn shroud(fighter: &Fighter) -> f64 {
    let by_itself = fighter.effects.iter().filter_map(|effect| match effect {
        Effect::Triggered { does, .. } => Some(&**does),
        _ => None,
    });
    let packets = fighter.abilities.iter().chain(by_itself);
    let packets = packets.flat_map(|ability| &ability.packets);
    let shrouds = packets.filter(|packet| {
        matches!(
            packet.effect,
            PacketEffect::State {
                kind: StateKind::Shrouded,
                ..
            }
        )
    });
    shrouds
        .map(|packet| number(packet.amount.flat, 0.0, 5000.0))
        .fold(0.0, f64::max)
}

/// What takes an ally near its holder only goes off with one there, and helps one of those.
pub(crate) fn beside_holder(allies: &mut Allies, when: &[Condition]) {
    for when in when {
        if let Condition::AllyWithin(radius) = *when {
            allies.sure = true;
            allies.zone.get_or_insert(Zone {
                radius,
                range: None,
                delay: 0.0,
            });
        }
    }
}

/// `cast` is how long its caster can be seen at it before it does anything. Whoever is at it for
/// longer than a moment goes on turning to its target, and each blow is only seen coming for that long,
/// unless the aim was set from the start.
pub(crate) fn shot(ability: &Ability, cast: f64) -> Shot {
    let width = match number(ability.width, 0.0, 5000.0) {
        unknown if unknown <= 0.0 => USUAL_WIDTH,
        width => width,
    };
    let speed = positive(ability.projectile_speed);
    let seen = if positive(ability.rooted) > 0.0 {
        cast
    } else {
        cast.min(WINDOW)
    };
    Shot {
        delay: seen + number(ability.lands_after, 0.0, 10.0),
        per_unit: if speed > 0.0 {
            1.0 / speed.max(1.0)
        } else {
            0.0
        },
        room: width + BODY,
        holds: 0.0,
    }
}

/// Seconds a hit keeps its target from walking, slows by how much they slow.
pub(crate) fn holds(payload: &Payload) -> f64 {
    use ControlKind::{Airborne, Root, Sleep, Stun};
    let still = [Stun, Root, Airborne, Sleep];
    let controls = payload.controls.iter();
    let controls = controls.filter(|(kind, _)| still.contains(kind));
    let slows = payload.slows.iter();
    controls.map(|(_, seconds)| seconds).sum::<f64>()
        + slows.map(|(share, seconds)| share * seconds).sum::<f64>()
}
