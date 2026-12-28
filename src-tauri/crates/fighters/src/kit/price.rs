//! What an ability takes from whoever casts it.

use combat::{Aim, DamageType, Delivery, Growth, Packet, PacketEffect};
use gamedata::kit::{Ability, Kit, Resource, Spared};

use super::cooldown;
use super::hits::Way;
use crate::context::Ctx;
use crate::formula::{lower, number, scaled};
use crate::guess;

/// Mana or energy: the simulator holds one reserve, of whichever the champion has.
pub(super) fn reserve(sheet: &Ability, rank: u8) -> f64 {
    let cost = sheet.cost.get(usize::from(rank) - 1).or(sheet.cost.last()).copied().unwrap_or(0.0);
    if matches!(sheet.resource, Resource::Mana | Resource::Energy) {
        cost.max(0.0)
    } else {
        0.0
    }
}

/// What an ability that is paid for by the second takes for as long as one use of it lasts. Where
/// it is left on, what switches it on is paid once.
pub(super) fn upkeep(ctx: &Ctx, sheet: &Ability, rank: u8, way: &Way, out: &mut combat::Ability) {
    let Some(upkeep) = &sheet.upkeep else { return };
    if !matches!(sheet.resource, Resource::Mana | Resource::Energy) {
        return;
    }
    let listed = cooldown::at(&upkeep.per_second, rank).unwrap_or(0.0);
    let of_bar = if upkeep.share_of_max > 0.0 { upkeep.share_of_max * ctx.stats().mana } else { 0.0 };
    if cooldown::stays_on(sheet, rank, way) {
        out.mana_first = std::mem::take(&mut out.mana_cost);
    }
    out.mana_cost += (listed + of_bar) * lasting(out);
}

/// Seconds one use is on: as long as what it delivers over time, or as it holds its caster.
fn lasting(out: &combat::Ability) -> f64 {
    let spread = out.packets.iter().filter_map(|packet| match packet.delivery {
        Delivery::OverTime { seconds } => Some(seconds),
        _ => None,
    });
    spread.chain(out.channel.map(|channel| channel.seconds)).fold(out.cast_time, f64::max)
}

/// A cost that `factor` multiplies and `step` adds to with each use, `most` times over, until
/// `seconds` go by without one. Whoever plays it stops short of what takes too much of the bar.
pub(super) fn grows(ctx: &Ctx, (factor, step): (f64, f64), most: f64, seconds: f64) -> Growth {
    let ceiling = guess::DEAREST_OF_BAR * ctx.stats().mana;
    Growth { factor, step, most, lasts: seconds, ceiling }
}

/// Health, which is paid whether the ability lands or not.
pub(super) fn health(ctx: &Ctx, kit: &Kit, sheet: &Ability, way: &Way) -> Option<Packet> {
    let price = sheet.health_cost.as_ref()?;
    let (delivery, times) = if price.per_second {
        let seconds = way.seconds.unwrap_or(guess::LASTING_SECONDS);
        (Delivery::OverTime { seconds }, seconds)
    } else {
        (Delivery::Instant, 1.0)
    };
    let paid = price.spared.as_ref().map_or(1.0, |spared| 1.0 - less(ctx, kit, spared, way.rank));
    let amount = scaled(lower(ctx, &price.amount, way.rank), times * paid);
    Some(Packet { effect: PacketEffect::Damage(DamageType::True), amount, delivery, aim: Aim::Caster, crit: false })
}

/// The share of the price not paid, over all the time the other key takes to come back.
fn less(ctx: &Ctx, kit: &Kit, spared: &Spared, rank: u8) -> f64 {
    let after = kit.abilities.iter().find(|ability| ability.slot == spared.after);
    let waits = after.and_then(|key| {
        let at = usize::from(ctx.who.rank(spared.after).max(1)) - 1;
        key.cooldown.get(at).or(key.cooldown.last())
    });
    let lasting = waits.map_or(0.0, |waits| (spared.seconds / waits.max(0.25)).min(1.0));
    (number(ctx, &spared.share, rank) * lasting).clamp(0.0, 1.0)
}
