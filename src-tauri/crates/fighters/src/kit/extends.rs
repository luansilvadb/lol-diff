//! What a key gives that starts over each time the champion hits: it is there for as long as the
//! champion goes on hitting.

use combat::{Packet, PacketEffect};
use gamedata::kit::{Kit, Mechanic, Slot, Trigger};

use super::{cooldown, rank};
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// Whether what `slot` gives never runs out in a fight: what renews it comes sooner than it ends.
fn never_ends(ctx: &Ctx, kit: &Kit, slot: Slot) -> bool {
    kit.mechanics.iter().any(|mechanic| match mechanic {
        Mechanic::Extends { slot: of, on, seconds } if *of == slot => {
            let lasts = number(ctx, seconds, rank::of(ctx.who, kit, mechanic));
            cooldown::rate(ctx, on) * lasts >= 1.0
        }
        _ => false,
    })
}

/// Lengthens the bonuses and states of the key where that is so.
pub(super) fn stretch(ctx: &Ctx, kit: &Kit, slot: Slot, packets: &mut [Packet]) {
    let more = by_takedown(ctx, kit, slot);
    let least = if never_ends(ctx, kit, slot) { guess::TRANSFORMED_SECONDS } else { 0.0 };
    if more <= 0.0 && least <= 0.0 {
        return;
    }
    let lasting = |packet: &mut Packet| match &mut packet.effect {
        PacketEffect::Boost { seconds, .. } | PacketEffect::State { seconds, .. } => Some(*seconds),
        _ => None,
    };
    let whole = packets.iter_mut().filter_map(lasting).fold(0.0, f64::max);
    for packet in packets {
        if let PacketEffect::Boost { seconds, .. } | PacketEffect::State { seconds, .. } = &mut packet.effect {
            // What ends before the rest is a burst at the start, not what the key goes on giving.
            if *seconds >= whole {
                *seconds = (*seconds + more).max(least);
            }
        }
    }
}

/// Seconds that a takedown while it lasts adds, for as often as there is one.
fn by_takedown(ctx: &Ctx, kit: &Kit, slot: Slot) -> f64 {
    let more = kit.mechanics.iter().filter_map(|mechanic| match mechanic {
        Mechanic::Extends { slot: of, on, seconds } if *of == slot && on.contains(&Trigger::Takedown) => {
            Some(guess::TAKEDOWN_MEANWHILE * number(ctx, seconds, rank::of(ctx.who, kit, mechanic)))
        }
        _ => None,
    });
    more.sum()
}

/// Writes down the ones that come too seldom to be counted on: another long cooldown.
pub(super) fn left_out(ctx: &Ctx, kit: &Kit, slot: Slot) {
    if !never_ends(ctx, kit, slot) && by_takedown(ctx, kit, slot) <= 0.0 {
        ctx.note(|| LeftOut::new(format!("{slot:?}"), "started over now and then", Why::NoWord, 0.0));
    }
}
