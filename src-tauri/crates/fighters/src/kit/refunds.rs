//! What brings keys back sooner.

use combat::{Aim, Effect, Packet, PacketEffect, Rule};
use gamedata::gear::{Refund, Refunded};
use gamedata::kit::{Kit, Slot, Trigger};

use super::keys::Key;
use super::{boost, hits, passes_on};
use crate::context::Ctx;
use crate::formula::{lower, scaled};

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

/// What each use of the key gives back.
pub(super) fn of_each_use(ctx: &Ctx, key: &Key) -> Vec<Packet> {
    let own = key.sheet.refunds.iter().filter(|refund| by_itself(key, refund.on));
    own.filter_map(|refund| give_back(ctx, &refund.refund, key.rank, ctx.who.casts.of(key.slot))).collect()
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
    for refund in key.sheet.refunds.iter().filter(|refund| !by_itself(key, refund.on)) {
        let (on, wait, share) = passes_on::comes(ctx, kit, key, refund.on);
        let mut packets: Vec<Packet> = give_back(ctx, &refund.refund, key.rank, itself).into_iter().collect();
        packets.iter_mut().for_each(|p| p.amount = scaled(std::mem::take(&mut p.amount), share));
        out.extend(hits::whenever(on, wait, packets));
    }
    out
}
