use super::amount::Amount;
use super::cast::{Aid, Cast};
use super::sanitize::{number, positive, share};
use crate::input::{Ability, Aim, Delivery, Packet, PacketEffect, Shape, Stats};
use crate::rules::pace;

/// No use comes out faster than this, which keeps even an instant burst continuous.
const SHORTEST_WINDOW: f64 = 0.25;

pub(crate) fn lower(ability: &Ability, owner: &Stats, level: u8) -> Cast {
    let cooldown = pace::cooldown(positive(ability.cooldown), owner.ability_haste);
    let cast_time = number(ability.cast_time, 0.0, 10.0);
    let range = number(ability.range, 0.0, 20_000.0);
    // A projectile lands on average halfway through its flight from where it is usually cast.
    let flight = match positive(ability.projectile_speed) {
        speed if speed > 0.0 => (0.5 * range / speed).min(1.0),
        _ => 0.0,
    };
    let stored = f64::from(ability.charges.max(1));
    let dash = number(ability.dash, 0.0, 3000.0);
    let mut cast = Cast {
        recharge: 1.0 / cooldown.max(SHORTEST_WINDOW),
        stored,
        mana_cost: positive(ability.mana_cost),
        cast_time,
        window: (cast_time + flight).max(SHORTEST_WINDOW),
        range: range + dash,
        dash,
        area: match ability.shape {
            Shape::Single => 1.0,
            Shape::Area { targets } => number(targets, 1.0, 5.0),
        },
        control: ability.control.map(|c| (c.kind, positive(c.seconds))),
        slow: ability.slow.map(|s| (share(s.share), positive(s.seconds))),
        ..Cast::default()
    };
    for packet in &ability.packets {
        add(&mut cast, packet, owner, level);
    }
    let harms = [cast.damage, cast.over_time, cast.on_attacks]
        .iter()
        .any(|damage| damage.iter().any(|amount| !amount.is_zero()));
    let aids = !cast.self_aid.is_zero() || !cast.ally_aid.is_zero();
    cast.offensive = harms || cast.control.is_some() || cast.slow.is_some() || !aids;
    cast
}

fn add(cast: &mut Cast, packet: &Packet, owner: &Stats, level: u8) {
    let amount = Amount::from_formula(&packet.amount, owner, level);
    match (packet.effect, packet.aim) {
        (PacketEffect::Damage(kind), Aim::Enemy) => match packet.delivery {
            Delivery::Instant => cast.damage[kind as usize].add(&amount),
            Delivery::OverTime { seconds } => {
                cast.over_time[kind as usize].add(&amount);
                cast.over_seconds = cast.over_seconds.max(number(seconds, 0.25, 60.0));
            }
            Delivery::NextAttacks { attacks } => {
                cast.on_attacks[kind as usize].add(&amount);
                cast.attacks = cast.attacks.max(number(attacks, 0.0, 100.0));
            }
        },
        (effect, Aim::Caster) => give(&mut cast.self_aid, effect, &amount),
        (effect, Aim::Ally(pick)) => {
            give(&mut cast.ally_aid, effect, &amount);
            cast.pick = Some(pick);
        }
        // Heals on enemies and self-damage are not part of the model.
        (PacketEffect::Heal | PacketEffect::Shield { .. }, Aim::Enemy) => {}
    }
}

fn give(aid: &mut Aid, effect: PacketEffect, amount: &Amount) {
    match effect {
        PacketEffect::Heal => aid.heal.add(amount),
        PacketEffect::Shield { seconds } => {
            aid.shield.add(amount);
            aid.shield_seconds = aid.shield_seconds.max(number(seconds, 0.25, 60.0));
        }
        PacketEffect::Damage(_) => {}
    }
}
