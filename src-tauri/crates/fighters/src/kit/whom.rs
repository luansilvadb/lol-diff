//! Whom what an ability gives goes to: the champion, an ally, or everyone near.

use combat::{Aim, AllyPick, Packet, PacketEffect};
use gamedata::kit::{Ability, Kit, Slot, Whom};

use crate::context::Ctx;
use crate::left_out::{LeftOut, Why};

/// Something for a friend, and for which.
pub(super) type Gift = (Whom, Packet);

/// Whom the bonus or state of that name is for, by the ability's sheet.
pub(super) fn named(sheet: &Ability, what: &dyn std::fmt::Debug) -> Whom {
    if sheet.helps.is_empty() {
        return Whom::Caster;
    }
    sheet.whom(&format!("{what:?}"))
}

/// Whom a heal or shield read as `source` is for. A mechanic that speaks of no `slot` took it from
/// the ability that still says so and no longer has it.
fn of(kit: &Kit, slot: Option<Slot>, source: &str) -> Whom {
    let has = |ability: &Ability| ability.hits.iter().any(|hit| hit.source == source);
    let its = |ability: &&Ability| slot.map_or_else(|| !has(ability), |slot| ability.slot == slot);
    let whom = |ability: &Ability| ability.whom(source);
    kit.abilities.iter().filter(its).map(whom).find(|whom| *whom != Whom::Caster).unwrap_or_default()
}

/// The gifts of one use, each on its way. The simulator picks one ally for a whole use, so the
/// one missing health comes first and what only protects or strengthens goes to the strongest.
pub(super) fn settle(ctx: &Ctx, from: &str, gifts: Vec<Gift>) -> Vec<Packet> {
    let mut out = Vec::with_capacity(gifts.len());
    if ctx.who.alone {
        for (whom, packet) in gifts {
            if matches!(whom, Whom::OtherAlly | Whom::OtherAllies) {
                ctx.note(|| LeftOut::new(from, name(&packet), Why::NoAlly, 0.0));
            } else {
                out.push(packet);
            }
        }
        return out;
    }
    let shared = || gifts.iter().filter(|(whom, _)| *whom != Whom::Caster);
    let everyone = shared().all(|(whom, _)| *whom == Whom::Team);
    let heals = shared().any(|(_, packet)| packet.effect == PacketEffect::Heal);
    let one = if heals { AllyPick::Neediest } else { AllyPick::Strongest };
    for (whom, packet) in gifts {
        let to = |pick| Packet { aim: Aim::Ally(pick), ..packet.clone() };
        let several = matches!(whom, Whom::Team | Whom::OtherAllies);
        if several && !everyone {
            ctx.note(|| LeftOut::new(from, format!("{} of the other allies", name(&packet)), Why::Guessed, 0.0));
        }
        match whom {
            Whom::Caster => out.push(packet),
            Whom::Team if everyone => out.push(to(AllyPick::All)),
            Whom::OtherAlly | Whom::OtherAllies | Whom::AllyOrSelf => out.push(to(one)),
            Whom::Both | Whom::Team => {
                out.push(to(one));
                out.push(packet);
            }
        }
    }
    out
}

/// Packets of a mechanic's hits, each with the name it was read under, on their way.
pub(super) fn sent(ctx: &Ctx, kit: &Kit, slot: Option<Slot>, packets: Vec<(&str, Packet)>) -> Vec<Packet> {
    let (friendly, harmful): (Vec<_>, Vec<_>) = packets.into_iter().partition(|(_, packet)| packet.aim == Aim::Caster);
    let gifts = friendly.into_iter().map(|(source, packet)| (of(kit, slot, source), packet)).collect();
    let from = slot.map_or_else(|| "passive".to_string(), |slot| format!("{slot:?}"));
    let mut out: Vec<Packet> = harmful.into_iter().map(|(_, packet)| packet).collect();
    out.extend(settle(ctx, &from, gifts));
    out
}

/// What a packet is, for the list of what was left out.
fn name(packet: &Packet) -> String {
    match packet.effect {
        PacketEffect::Boost { stat, .. } => format!("{stat:?}"),
        PacketEffect::State { kind, .. } => format!("{kind:?}"),
        PacketEffect::Shield { .. } => "Shield".to_string(),
        other => format!("{other:?}"),
    }
}

/// A key that either helps a friend or hurts an enemy: with friends it helps, alone it hurts.
pub(super) fn one_use(ctx: &Ctx, from: &str, out: &mut combat::Ability) {
    let other = if ctx.who.alone { "cast on an ally" } else { "cast on an enemy" };
    ctx.note(|| LeftOut::new(from, other, Why::OtherForm, 0.0));
    let hurts = ctx.who.alone;
    out.packets.retain(|packet| (packet.aim == Aim::Enemy) == hurts);
    if !hurts {
        out.controls.clear();
        out.slows.clear();
        (out.aimed, out.width, out.shape) = (false, 0.0, combat::Shape::Single);
    }
}
