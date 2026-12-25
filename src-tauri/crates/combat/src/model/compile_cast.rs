use super::cast::{Cast, Mod, Waits};
use super::compile_packet::Adding;
use super::lower::Against;
use super::sanitize::{number, positive, share};
use crate::input::{Ability, Shape};
use crate::rules::pace;

/// No use comes out faster than this, which keeps even an instant burst continuous.
const SHORTEST_WINDOW: f64 = 1.0;

pub(crate) fn lower(
    ability: &Ability,
    index: usize,
    ctx: &Against,
    mods: &mut Vec<Mod>,
    stance: f64,
) -> Cast {
    let owner = ctx.own();
    let cooldown = pace::cooldown(positive(ability.cooldown), owner.ability_haste);
    let cast_time = number(ability.cast_time, 0.0, 10.0);
    let range = number(ability.range, 0.0, 20_000.0);
    // A projectile lands on average halfway through its flight from where it is usually cast.
    let flight = match positive(ability.projectile_speed) {
        speed if speed > 0.0 => (0.5 * range / speed).min(1.0),
        _ => 0.0,
    };
    let dash = number(ability.dash, 0.0, 3000.0);
    let mut cast = Cast {
        source: index as u8,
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
        controls: ability
            .controls
            .iter()
            .map(|c| (c.kind, number(c.seconds, 0.0, 60.0)))
            .collect(),
        slows: ability
            .slows
            .iter()
            .map(|s| (share(s.share), number(s.seconds, 0.0, 60.0)))
            .collect(),
        on_hit: number(ability.on_hit, 0.0, 10.0),
        resets_attack: ability.resets_attack,
        channel: ability.channel,
        ..Cast::default()
    };
    let mut adding = Adding {
        ctx,
        mods,
        times: 1.0,
    };
    for packet in &ability.packets {
        adding.add(&mut cast, packet);
    }
    if let Some(recast) = &ability.recast {
        cast.casts += f64::from(recast.times);
        adding.times = f64::from(recast.times);
        for packet in &recast.packets {
            adding.add(&mut cast, packet);
        }
    }
    let harms = !(cast.strikes.is_empty() && cast.over_time.is_empty() && cast.empowers.is_empty());
    let aids = !cast.self_aid.is_empty() || !cast.ally_aid.is_empty();
    let hinders = !cast.controls.is_empty() || !cast.slows.is_empty() || !cast.foe_mods.is_empty();
    let aid = [&cast.self_aid, &cast.ally_aid];
    cast.waits = if harms || hinders || !aids {
        Waits::Foe
    } else if aid
        .iter()
        .any(|a| a.heal.is_some() || !a.shields.is_empty())
    {
        Waits::Wound
    } else if aid.iter().any(|a| !a.states.is_empty()) {
        Waits::Threat
    } else {
        Waits::Fight
    };
    cast
}
