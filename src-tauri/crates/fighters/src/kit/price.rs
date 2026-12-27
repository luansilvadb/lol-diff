//! What an ability takes from whoever casts it.

use combat::{Aim, DamageType, Delivery, Packet, PacketEffect};
use gamedata::kit::{Ability, Kit, Resource, Spared};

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
