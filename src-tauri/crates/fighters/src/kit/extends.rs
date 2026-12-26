//! What a key gives that starts over each time the champion hits: it is there for as long as the
//! champion goes on hitting.

use combat::{Packet, PacketEffect};
use gamedata::kit::{Kit, Mechanic, Slot};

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
    if !never_ends(ctx, kit, slot) {
        return;
    }
    for packet in packets {
        if let PacketEffect::Boost { seconds, .. } | PacketEffect::State { seconds, .. } = &mut packet.effect {
            *seconds = seconds.max(guess::TRANSFORMED_SECONDS);
        }
    }
}

/// Writes down the ones that come too seldom to be counted on: a takedown, another long cooldown.
pub(super) fn left_out(ctx: &Ctx, kit: &Kit, slot: Slot) {
    if !never_ends(ctx, kit, slot) {
        ctx.note(|| LeftOut::new(format!("{slot:?}"), "started over now and then", Why::NoWord, 0.0));
    }
}
