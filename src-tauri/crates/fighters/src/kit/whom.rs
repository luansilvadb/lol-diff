//! Whom what an ability gives goes to: the champion, an ally, or everyone near.

use combat::{Aim, AllyPick, BoostStat, Effect, Packet, PacketEffect};
use gamedata::kit::{Ability, Hit, HitKind, Kit, LeapTo, Slot, Target, Whom};

use crate::around;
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

/// Whether the key is of no use to one who fights alone: it is cast on an ally, or takes the champion
/// to one, and nothing it gives is for the champion.
pub(super) fn needs_a_friend(sheet: &Ability) -> bool {
    let to_an_ally = sheet.target == Target::Ally || sheet.dash.is_some_and(|dash| dash.to == LeapTo::Ally);
    let gives = |hit: &&Hit| matches!(hit.kind, HitKind::Heal | HitKind::Shield);
    let given = sheet.hits.iter().filter(gives).map(|hit| sheet.whom(&hit.source));
    let raised = sheet.boosts.iter().map(|raised| named(sheet, &raised.stat));
    let states = sheet.states.iter().map(|state| named(sheet, &state.kind));
    let only_theirs = |whom: Whom| matches!(whom, Whom::OtherAlly | Whom::OtherAllies);
    to_an_ally && given.chain(raised).chain(states).all(only_theirs)
}

/// Whom a heal or shield read as `source` is for. A mechanic that speaks of no `slot` took it from
/// the ability that still says so and no longer has it.
pub(super) fn of(kit: &Kit, slot: Option<Slot>, source: &str) -> Whom {
    let has = |ability: &Ability| ability.hits.iter().any(|hit| hit.source == source);
    let its = |ability: &&Ability| slot.map_or_else(|| !has(ability), |slot| ability.slot == slot);
    let whom = |ability: &Ability| ability.whom(source);
    kit.abilities.iter().filter(its).map(whom).find(|whom| *whom != Whom::Caster).unwrap_or_default()
}

/// The one ally a use goes to. What heals goes to whoever misses the most health, the champion too
/// where it can be; what protects, to whoever has the most to lose; the rest, to the strongest. With
/// nobody left, those two go to the champion where they can.
fn one(gifts: &[Gift]) -> AllyPick {
    let single = || gifts.iter().filter(|(whom, _)| matches!(whom, Whom::OtherAlly | Whom::AllyOrSelf | Whom::Both));
    let protects = |effect| {
        matches!(
            effect,
            PacketEffect::Shield { .. }
                | PacketEffect::State { .. }
                | PacketEffect::Boost { stat: BoostStat::DamageReduction, .. }
        )
    };
    let (other, or_self) = if single().any(|(_, packet)| packet.effect == PacketEffect::Heal) {
        (AllyPick::Neediest, AllyPick::NeediestOrCaster)
    } else if single().any(|(_, packet)| protects(packet.effect)) {
        (AllyPick::StrongestInDanger, AllyPick::StrongestInDangerOrCaster)
    } else {
        (AllyPick::Strongest, AllyPick::StrongestOrCaster)
    };
    let only_others = single().any(|(whom, _)| *whom != Whom::AllyOrSelf);
    if only_others {
        other
    } else {
        or_self
    }
}

/// The gifts of one use, each on its way. The simulator picks one ally for a whole use.
pub(super) fn settle(ctx: &Ctx, from: &str, gifts: Vec<Gift>) -> Vec<Packet> {
    let mut out = Vec::with_capacity(gifts.len());
    let one = one(&gifts);
    for (whom, packet) in gifts {
        let to = |pick| Packet { aim: Aim::Ally(pick), ..packet.clone() };
        match whom {
            Whom::OtherAlly | Whom::OtherAllies if ctx.who.alone => {
                ctx.note(|| LeftOut::new(from, name(&packet), Why::NoAlly, 0.0));
            }
            _ if ctx.who.alone => out.push(packet),
            Whom::Caster => out.push(packet),
            Whom::Team => out.push(to(AllyPick::All)),
            Whom::OtherAllies => out.push(to(AllyPick::Others)),
            Whom::OtherAlly | Whom::AllyOrSelf => out.push(to(one)),
            Whom::Both => {
                out.push(to(one));
                out.push(packet);
            }
        }
    }
    out
}

/// What an effect of the passive gives to everyone near reaches as far as the passive does.
pub(super) fn within(kit: &Kit, mut effect: Effect) -> Effect {
    let several = |packet: &Packet| matches!(packet.aim, Aim::Ally(AllyPick::All | AllyPick::Others));
    if let Effect::Triggered { does, .. } = &mut effect {
        if does.width <= 0.0 && does.packets.iter().any(several) {
            let passive = kit.abilities.iter().find(|sheet| sheet.slot == Slot::P);
            does.width = passive.and_then(|sheet| sheet.width).unwrap_or(0.0);
            around::set_off(does, false);
        }
    }
    effect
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
