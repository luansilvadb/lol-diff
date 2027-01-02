use super::amount::Live;
use super::cast::{Allies, Cast};
use super::compile_heals::{follow, kept};
use super::compile_packet::Adding;
use super::compile_reach::{holds, shot, walkable, zone};
use super::compile_time::{during, late};
use super::compile_waits::{aid, drains, only_for_others, shots, waits};
use super::lower::Against;
use super::modifier::Mod;
use super::payload::{Bundle, Reach};
use super::sanitize::{number, positive, share};
use crate::input::{Ability, Channel, Growth, Shape, Shared};
use crate::outcome::Source;
use crate::rules::pace;
use crate::sim::constants::{MAX_SIDE, WINDOW};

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
    let whole = cast_time + number(ability.channeled.after, 0.0, 10.0);
    let stream = ability
        .channel
        .map_or(0.0, |c| number(c.seconds, 0.0, 60.0));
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
        mana_first: positive(ability.mana_first),
        growth: ability.growth.map(growth),
        cast_time: whole,
        wind_up: cast_time - during,
        lasts: whole.max(stream),
        stands: ability.channeled.stands,
        breaks: ability.channeled.breaks,
        tethers: ability.channeled.breaks && ability.channeled.tethers,
        at_end: ability.channeled.at_end,
        // An area that opens where it is put has a speed in the records, and nothing in the air.
        flies: positive(ability.projectile_speed) > 0.0
            && (ability.aimed || ability.shape == Shape::Single),
        rooted: number(ability.rooted, 0.0, cast_time),
        // A fighter steps in to use what reaches less than its own attacks.
        range: range.max(stance) + dash,
        dash,
        to_foe: ability.dash_needs_enemy,
        lands_after: ctx.felt(number(ability.lands_after, 0.0, 10.0)) + late,
        area: match ability.shape {
            Shape::Single | Shape::Beside { .. } => 1.0,
            Shape::Area { targets } => number(targets, 1.0, 5.0),
            Shape::Everyone => MAX_SIDE as f64,
        },
        everyone: ability.shape == Shape::Everyone,
        beside: match ability.shape {
            Shape::Beside { targets } => number(targets, 0.0, 5.0),
            _ => 0.0,
        },
        casts: 1.0,
        worth: 1.0,
        on_hit: number(ability.on_hit, 0.0, 10.0),
        resets_attack: ability.resets_attack,
        life_steal: share(ability.life_steal),
        gives_back: ability.gives_back.map(|raw| kept(raw, ctx)),
        channel: ability.channel.map(channel),
        heals_on_hit: ability.heals_on_hit,
        needs: ability.needs,
        shot: walkable(ability).then(|| {
            shot(
                ability,
                cast_time - during - number(ability.held, 0.0, cast_time - during),
            )
        }),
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
        sure: false,
    });
    follow(&mut cast.payload, cast.on_hit > 0.0);
    // Health drained by the second is damage taken; a price paid at the press is not.
    cast.drains_itself = cast.payload.over.own.as_ref().is_some_and(|own| !own.costs.is_empty());
    cast.on_hit_at = apart(&cast.payload.now);
    cast.aid = aid(&cast);
    cast.drains = drains(&cast.payload);
    let away = cast.payload.friendly().filter_map(|p| p.retreat.as_ref());
    cast.retreat = away.map(|a| a.typical(&Live::default(), ctx.user)).sum();
    cast.waits = waits(&cast);
    let pressed = matches!(by, Source::Ability(_));
    let others = pressed && only_for_others(&cast);
    if let Some(allies) = &mut cast.pick {
        allies.sure = others;
    }
    if let Some(shared) = &ability.shared {
        let shared = share_out(&mut cast, shared, ctx);
        for added in &mut mods[first_mod..] {
            added.shared = Some((shared, ctx.user));
        }
    }
    cast
}

/// With nothing for whom it is aimed at, its blows are those around or beside.
fn apart(now: &Bundle) -> Option<Reach> {
    let mut wide = now.wide.iter().filter(|wide| !wide.damage.is_empty());
    let first = wide.next().filter(|_| now.damage.is_empty());
    first.map(|wide| wide.reach)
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
        for parcel in [&mut bundle.own, &mut bundle.ally].into_iter().flatten() {
            parcel.shared = Some((shared, times));
        }
    }
    cast.shared = Some(shared);
    shared
}

fn growth(raw: Growth) -> Growth {
    Growth {
        factor: number(raw.factor, 1.0, 4.0),
        step: positive(raw.step),
        most: number(raw.most, 0.0, 20.0),
        lasts: number(raw.lasts, 0.0, 120.0),
        ceiling: positive(raw.ceiling),
    }
}

fn channel(raw: Channel) -> Channel {
    Channel {
        seconds: number(raw.seconds, 0.0, 60.0),
        per_second: number(raw.per_second, 0.0, 100.0),
        on_hit: number(raw.on_hit, 0.0, 10.0),
        ..raw
    }
}
