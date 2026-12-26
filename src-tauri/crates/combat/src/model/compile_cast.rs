use super::amount::{Amount, Live};
use super::cast::{Allies, Cast, Waits};
use super::compile_packet::Adding;
use super::compile_reach::{holds, shot, walkable, zone};
use super::compile_time::{during, late};
use super::lower::Against;
use super::modifier::Mod;
use super::payload::Payload;
use super::sanitize::{number, positive, share};
use crate::input::{Ability, Channel, Shape, Shared};
use crate::outcome::Source;
use crate::rules::pace;
use crate::sim::constants::{MAX_UNITS, WINDOW};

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
    let during = during(ability, cast_time);
    let late = match by {
        // Nobody casts what goes off on its own.
        Source::Effect(_) => 0.0,
        _ => late(flight + cast_time - during),
    };
    let mut cast = Cast {
        by,
        recharge: 1.0 / cooldown.max(WINDOW),
        stored: f64::from(ability.charges.max(1)),
        wait: match ability.charges {
            0 | 1 => 0.0,
            _ => number(ability.charge_wait, 0.0, 60.0),
        },
        mana_cost: positive(ability.mana_cost),
        cast_time,
        wind_up: cast_time - during,
        // A fighter steps in to use what reaches less than its own attacks.
        range: range.max(stance) + dash,
        dash,
        to_foe: ability.dash_needs_enemy,
        lands_after: ctx.felt(number(ability.lands_after, 0.0, 10.0)) + late,
        area: match ability.shape {
            Shape::Single => 1.0,
            Shape::Area { targets } => number(targets, 1.0, 5.0),
        },
        casts: 1.0,
        worth: 1.0,
        on_hit: number(ability.on_hit, 0.0, 10.0),
        resets_attack: ability.resets_attack,
        channel: ability.channel.map(channel),
        needs: ability.needs,
        shot: walkable(ability).then(|| shot(ability, cast_time - during)),
        ..Cast::default()
    };
    cast.payload.controls = ability
        .controls
        .iter()
        .map(|c| (c.kind, ctx.felt(number(c.seconds, 0.0, 60.0))))
        .collect();
    cast.payload.slows = ability
        .slows
        .iter()
        .map(|s| (share(s.share), ctx.felt(number(s.seconds, 0.0, 60.0))))
        .collect();
    if let Some(shot) = &mut cast.shot {
        shot.holds = holds(&cast.payload);
    }
    let first_mod = mods.len();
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
    cast.pick = adding.pick.map(|pick| Allies {
        pick,
        zone: zone(ability, pick),
    });
    // With nothing for whom it is aimed at, its blows are those around or beside.
    if cast.payload.now.damage.is_empty() {
        let mut wide = cast
            .payload
            .now
            .wide
            .iter()
            .filter(|w| !w.damage.is_empty());
        cast.on_hit_at = wide.next().map(|w| w.reach);
    }
    cast.aid = aid(&cast);
    cast.drains = drains(&cast.payload);
    let away = cast.payload.friendly().filter_map(|p| p.retreat.as_ref());
    cast.retreat = away.map(|a| a.typical(&Live::default(), ctx.user)).sum();
    cast.waits = waits(&cast);
    if let Some(shared) = &ability.shared {
        let shared = share_out(&mut cast, shared, ctx);
        for added in &mut mods[first_mod..] {
            added.shared = Some((shared, ctx.user));
        }
    }
    cast
}

/// Marks what the cast does as shared by its group.
fn share_out(cast: &mut Cast, shared: &Shared, ctx: &Against) -> Shared {
    let shared = Shared {
        group: shared.group,
        seconds: ctx.felt(number(shared.seconds, 0.0, 120.0)),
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
    cast.shared = Some(shared);
    shared
}

fn channel(raw: Channel) -> Channel {
    Channel {
        seconds: number(raw.seconds, 0.0, 60.0),
        per_second: number(raw.per_second, 0.0, 100.0),
        on_hit: number(raw.on_hit, 0.0, 10.0),
        ..raw
    }
}

/// How many times one use delivers what it does at once.
fn shots(cast: &Cast) -> f64 {
    let shots = |c: Channel| c.per_second * c.seconds;
    cast.channel.map_or(1.0, shots).max(1.0)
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
            p.heal.as_deref().map_or(0.0, most) + shields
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
