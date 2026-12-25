use super::amount::{Amount, Live};
use super::cast::{Cast, Shot, Waits};
use super::compile_packet::Adding;
use super::lower::Against;
use super::modifier::Mod;
use super::payload::Payload;
use super::sanitize::{number, positive, share};
use crate::input::{Ability, Channel, ControlKind, Shape, Shared};
use crate::outcome::Source;
use crate::rules::pace;
use crate::sim::constants::MAX_UNITS;

/// No use comes out faster than this, which keeps even an instant burst continuous.
const SHORTEST_WINDOW: f64 = 1.0;

/// Width assumed of a skill shot whose own is not known, and the body it has to touch.
const USUAL_WIDTH: f64 = 120.0;
const BODY: f64 = 65.0;

/// `haste` is what shortens its cooldown.
pub(crate) fn lower(
    ability: &Ability,
    by: Source,
    ctx: &Against,
    mods: &mut Vec<Mod>,
    stance: f64,
    haste: f64,
) -> Cast {
    let cooldown = pace::cooldown(positive(ability.cooldown), haste);
    let cast_time = number(ability.cast_time, 0.0, 10.0);
    let range = number(ability.range, 0.0, 20_000.0);
    // A projectile lands on average halfway through its flight from where it is usually cast.
    let flight = match positive(ability.projectile_speed) {
        speed if speed > 0.0 => (0.5 * range / speed).min(1.0),
        _ => 0.0,
    };
    let dash = number(ability.dash, 0.0, 3000.0);
    let mut cast = Cast {
        by,
        recharge: 1.0 / cooldown.max(SHORTEST_WINDOW),
        stored: f64::from(ability.charges.max(1)),
        mana_cost: positive(ability.mana_cost),
        cast_time,
        window: (cast_time + flight).max(SHORTEST_WINDOW),
        // A fighter steps in to use what reaches less than its own attacks.
        range: range.max(stance) + dash,
        dash,
        area: match ability.shape {
            Shape::Single => 1.0,
            Shape::Area { targets } => number(targets, 1.0, 5.0),
        },
        casts: 1.0,
        on_hit: number(ability.on_hit, 0.0, 10.0),
        resets_attack: ability.resets_attack,
        channel: ability.channel,
        shot: ability.aimed.then(|| shot(ability, cast_time)),
        ..Cast::default()
    };
    cast.payload.controls = ability
        .controls
        .iter()
        .map(|c| (c.kind, number(c.seconds, 0.0, 60.0)))
        .collect();
    cast.payload.slows = ability
        .slows
        .iter()
        .map(|s| (share(s.share), number(s.seconds, 0.0, 60.0)))
        .collect();
    if let Some(shot) = &mut cast.shot {
        let controls = cast.payload.controls.iter().filter(|(kind, _)| {
            matches!(
                kind,
                ControlKind::Stun | ControlKind::Root | ControlKind::Airborne
            )
        });
        let slows = cast
            .payload
            .slows
            .iter()
            .map(|(share, seconds)| share * seconds);
        shot.holds = controls.map(|(_, seconds)| seconds).sum::<f64>() + slows.sum::<f64>();
    }
    let mut adding = Adding::new(ctx, mods);
    for packet in &ability.packets {
        adding.add(&mut cast.payload, packet);
    }
    if let Some(recast) = &ability.recast {
        cast.casts += f64::from(recast.times);
        adding.times = f64::from(recast.times);
        for packet in &recast.packets {
            adding.add(&mut cast.payload, packet);
        }
    }
    cast.pick = adding.pick;
    cast.aid = aid(&cast);
    cast.drains = drains(&cast.payload);
    let away = cast.payload.friendly().filter_map(|p| p.retreat.as_ref());
    cast.retreat = away.map(|a| a.typical(&Live::default(), ctx.user)).sum();
    cast.waits = waits(&cast);
    if let Some(shared) = &ability.shared {
        share_out(&mut cast, shared);
    }
    cast
}

/// Marks what the cast gives as shared by its group.
fn share_out(cast: &mut Cast, shared: &Shared) {
    let shared = Shared {
        group: shared.group,
        seconds: number(shared.seconds, 0.0, 120.0),
        share: share(shared.share),
    };
    let shots = shots(cast);
    let payload = &mut cast.payload;
    let attacks = payload.attacks.max(1.0);
    for (bundle, times) in payload
        .bundles_mut()
        .into_iter()
        .zip([shots, 1.0, attacks, 1.0])
    {
        for parcel in [&mut bundle.own, &mut bundle.ally] {
            parcel.shared = Some((shared, times));
        }
    }
}

/// How many times one use delivers what it does at once.
fn shots(cast: &Cast) -> f64 {
    let shots = |c: Channel| number(c.per_second, 0.0, 100.0) * number(c.seconds, 0.0, 60.0);
    cast.channel.map_or(1.0, shots).max(1.0)
}

fn shot(ability: &Ability, cast_time: f64) -> Shot {
    let width = match number(ability.width, 0.0, 5000.0) {
        unknown if unknown <= 0.0 => USUAL_WIDTH,
        width => width,
    };
    let speed = positive(ability.projectile_speed);
    Shot {
        delay: cast_time,
        per_unit: if speed > 0.0 {
            1.0 / speed.max(1.0)
        } else {
            0.0
        },
        room: width + BODY,
        holds: 0.0,
    }
}

fn aid(cast: &Cast) -> f64 {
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
            p.heal.as_ref().map_or(0.0, most) + shields
        })
        .sum();
    each * shots(cast)
}

fn drains(payload: &Payload) -> bool {
    let mut friendly = payload.friendly();
    friendly.any(|p| p.heal.as_ref().is_some_and(|heal| heal.of_dealt != 0.0))
}

fn waits(cast: &Cast) -> Waits {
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
