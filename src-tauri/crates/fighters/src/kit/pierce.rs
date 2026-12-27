//! Armor one key alone ignores, which the simulator has no word for: against the armor of an
//! ordinary fighter it is worth that much more physical damage.

use combat::{DamageType, PacketEffect};
use gamedata::kit::Formula;

use crate::context::{ordinary, Ctx};
use crate::formula::{number, scaled};
use crate::left_out::{LeftOut, Why};

pub(super) fn through(ctx: &Ctx, from: &str, ignored: &Formula, rank: u8, out: &mut combat::Ability) {
    let ignored = number(ctx, ignored, rank);
    let armor = ordinary().armor;
    let more = (100.0 + armor) / (100.0 + armor * (1.0 - ignored));
    ctx.note(|| LeftOut::new(from, "the armor it ignores, as an ordinary one", Why::Guessed, ignored));
    let hurts = |effect| matches!(effect, PacketEffect::Damage(DamageType::Physical));
    for packet in out.packets.iter_mut().filter(|packet| hurts(packet.effect)) {
        packet.amount = scaled(std::mem::take(&mut packet.amount), more);
    }
}
