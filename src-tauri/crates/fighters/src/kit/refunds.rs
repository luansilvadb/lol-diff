//! What brings keys back sooner.

use combat::{Aim, Delivery, Effect, Packet, PacketEffect, Rule};
use gamedata::gear::{Refund, Refunded};
use gamedata::kit::{Kit, Slot, Trigger};

use super::keys::Key;
use super::{boost, hits, passes_on};
use crate::context::Ctx;
use crate::formula::{lower, number, scaled};

/// Cooldown given back, to the abilities the refund names; `itself` is the mask of its own.
pub(crate) fn give_back(ctx: &Ctx, refund: &Refund, rank: u8, itself: u16) -> Option<Packet> {
    let casts = &ctx.who.casts;
    let abilities = match refund.what {
        Refunded::Itself => itself,
        Refunded::BasicAbilities => casts.basic(),
        Refunded::Ultimate => casts.of(Slot::R),
        Refunded::Abilities => casts.own(),
    };
    let (amount, share) = match (&refund.seconds, &refund.share) {
        (Some(seconds), _) => (seconds, false),
        (None, share) => (share.as_ref()?, true),
    };
    let packet = boost::packet(PacketEffect::Refund { abilities, share }, lower(ctx, amount, rank), Aim::Caster);
    (abilities != 0).then_some(packet)
}

/// Whether the key gives it back by being used, not something else.
fn by_itself(key: &Key, on: Trigger) -> bool {
    matches!(on, Trigger::Hit(slot) | Trigger::Cast(slot) if slot == key.slot)
}

/// Seconds the attacks give it for, where a key that lasts a while brings other keys back with
/// them: only while it is up.
fn while_up(ctx: &Ctx, key: &Key, on: Trigger, what: Refunded) -> Option<f64> {
    let others = on == Trigger::Attack && what != Refunded::Itself;
    let boosts = key.sheet.boosts.iter().filter(|raised| others && !raised.conditional);
    let lasts = boosts.filter_map(|raised| raised.duration.as_ref()).map(|given| number(ctx, given, key.rank));
    lasts.reduce(f64::max).filter(|seconds| *seconds > 0.0)
}

/// What each use of the key gives back, at once or on the attacks made while it is up.
pub(super) fn of_each_use(ctx: &Ctx, key: &Key) -> Vec<Packet> {
    let itself = ctx.who.casts.of(key.slot);
    let packet = |refund: &gamedata::kit::CooldownRefund| {
        let lasts = while_up(ctx, key, refund.on, refund.refund.what);
        let delivery = match lasts {
            Some(seconds) => Delivery::OnAttacks { seconds },
            None if by_itself(key, refund.on) => Delivery::Instant,
            None => return None,
        };
        give_back(ctx, &refund.refund, key.rank, itself).map(|packet| Packet { delivery, ..packet })
    };
    key.sheet.refunds.iter().filter_map(packet).collect()
}

/// What lasts all fight because of a key: a cooldown attack speed shortens, and time given back
/// by something other than the key itself.
pub(super) fn rules(ctx: &Ctx, kit: &Kit, key: &Key) -> Vec<Effect> {
    let itself = 1u16 << key.index;
    let mut out = Vec::new();
    if let Some(faster) = key.sheet.cooldown_by_attack_speed {
        let (per_bonus, at_most) = (faster.per_bonus, faster.at_most);
        out.push(Effect::Rule(Rule::Tempo { abilities: itself, per_bonus, at_most }));
    }
    let always = |refund: &&gamedata::kit::CooldownRefund| {
        !by_itself(key, refund.on) && while_up(ctx, key, refund.on, refund.refund.what).is_none()
    };
    for refund in key.sheet.refunds.iter().filter(always) {
        let (on, wait, share) = passes_on::comes(ctx, kit, key, refund.on);
        let mut packets: Vec<Packet> = give_back(ctx, &refund.refund, key.rank, itself).into_iter().collect();
        packets.iter_mut().for_each(|p| p.amount = scaled(std::mem::take(&mut p.amount), share));
        out.extend(hits::whenever(on, wait, packets));
    }
    out
}
