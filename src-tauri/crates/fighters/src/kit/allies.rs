//! What a champion does for the others of its team beside healing and shielding them.

use combat::{Aim, BoostStat, Delivery, Packet, PacketEffect, Shape};
use gamedata::kit::{Ability, Hit, Kit, Mechanic, Slot, Target, Timing, Whom};

use super::hits::{self, Way};
use super::{boost, whom};
use crate::context::{ordinary, Ctx};
use crate::formula::{lower, scaled};
use crate::guess;
use crate::left_out::{LeftOut, Why};
use crate::words;

/// Whether the champion's own attacks carry a hit its sheet may give to others.
pub(super) fn own_too(ctx: &Ctx, sheet: &Ability, hit: &Hit) -> bool {
    match sheet.whom(&hit.source) {
        Whom::Caster | Whom::Both | Whom::Team => true,
        Whom::OtherAlly | Whom::OtherAllies => false,
        Whom::AllyOrSelf => ctx.who.alone,
    }
}

/// Puts on `lent` what an ally's attacks carry for the champion, at the pace an ordinary one
/// attacks. Whether the champion's own attacks still carry it.
pub(super) fn lend(ctx: &Ctx, sheet: &Ability, hit: &Hit, way: &Way, share: f64, lent: &mut Vec<Packet>) -> bool {
    let rides = matches!(hit.timing, Timing::NextAttack | Timing::PerAttack);
    let Some(kind) = words::damage(hit.kind).filter(|_| rides && sheet.whom(&hit.source) != Whom::Caster) else {
        return true;
    };
    let own = own_too(ctx, sheet, hit);
    if ctx.who.alone {
        if !own {
            ctx.note(|| LeftOut::new(format!("{:?}", sheet.slot), &hit.source, Why::NoAlly, 0.0));
        }
        return own;
    }
    let rate = ordinary().attack_speed;
    let whole = hits::amount(ctx, hit, way.rank);
    let (amount, seconds) = match hit.timing {
        Timing::PerAttack => {
            let seconds = way.given.or(way.seconds).unwrap_or(guess::LASTING_SECONDS);
            (scaled(whole, seconds * rate), seconds)
        }
        _ => (whole, way.attacks.unwrap_or(hit.count).max(1.0) / rate),
    };
    let effect = PacketEffect::Damage(kind);
    let delivery = Delivery::OverTime { seconds };
    lent.push(Packet { effect, amount: scaled(amount, share), delivery, aim: Aim::Enemy, crit: hits::crits(hit) });
    own
}

/// An ally's attacks land on whom the ally picks, however many the key itself reaches.
pub(super) fn hand_over(out: &mut combat::Ability, lent: Vec<Packet>) {
    let reached = match out.shape {
        Shape::Area { targets } => targets.max(1.0),
        Shape::Everyone => 5.0,
        Shape::Beside { targets } => targets.max(1.0),
        Shape::Single => 1.0,
    };
    let one = |packet: Packet| Packet { amount: scaled(packet.amount.clone(), 1.0 / reached), ..packet };
    out.packets.extend(lent.into_iter().map(one));
}

/// How many carry a blow the sheet gives to the allies the champion touches: alone, the champion.
pub(super) fn touched(ctx: &Ctx, kit: &Kit, dealt: &[Hit]) -> f64 {
    let theirs = dealt.iter().any(|hit| whom::of(kit, None, &hit.source) == Whom::OtherAllies);
    if theirs && !ctx.who.alone {
        guess::ALLIES_TOUCHED
    } else {
        1.0
    }
}

/// A key that either helps a friend or hurts an enemy does each in its share of the uses.
pub(super) fn split(ctx: &Ctx, from: &str, out: &mut combat::Ability) {
    ctx.note(|| LeftOut::new(from, "how often it goes to an ally", Why::Guessed, guess::ON_A_FRIEND));
    let harm = 1.0 - guess::ON_A_FRIEND;
    for packet in &mut out.packets {
        let part = if packet.aim == Aim::Enemy { harm } else { guess::ON_A_FRIEND };
        packet.amount = scaled(std::mem::take(&mut packet.amount), part);
    }
    out.controls.iter_mut().for_each(|control| control.seconds *= harm);
    out.slows.iter_mut().for_each(|slow| slow.seconds *= harm);
}

/// The lifting of controls, to whom the sheet says.
pub(super) fn cleanse(ctx: &Ctx, from: &str, sheet: &Ability, packet: Packet) -> Vec<Packet> {
    whom::settle(ctx, from, vec![(sheet.whom("Cleanse"), packet)])
}

/// A wall against projectiles takes part of what those behind it would take.
pub(super) fn screen(sheet: &Ability, way: &Way) -> Option<whom::Gift> {
    let whom = sheet.whom("Screen");
    let seconds = way.seconds.unwrap_or(guess::LASTING_SECONDS);
    let effect = PacketEffect::Boost { stat: BoostStat::DamageReduction, seconds };
    let kept = boost::packet(effect, combat::Formula::flat(guess::SCREENED), Aim::Caster);
    (whom != Whom::Caster).then_some((whom, kept))
}

/// Whether the key gives a second life, which an ally can have instead.
pub(super) fn rescues(kit: &Kit, sheet: &Ability) -> bool {
    let revives = kit.mechanics.iter().any(|mechanic| matches!(mechanic, Mechanic::Revive { .. }));
    sheet.slot == Slot::R && sheet.target == Target::Ally && revives
}

/// With friends the second life is also kept for the one most in danger: the health it would give
/// back, held for a while. Half of the uses are still the champion's own, so each comes half as
/// often.
pub(super) fn rescue(ctx: &Ctx, kit: &Kit, sheet: &Ability, rank: u8, out: &mut combat::Ability) -> Option<whom::Gift> {
    if ctx.who.alone || !rescues(kit, sheet) {
        return None;
    }
    let health = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Revive { health, .. } => Some(lower(ctx, health, rank)),
        _ => None,
    })?;
    out.cooldown /= guess::ON_A_FRIEND;
    let effect = PacketEffect::Shield { seconds: guess::LASTING_SECONDS, magic_only: false };
    Some((Whom::AllyOrSelf, boost::packet(effect, health, Aim::Caster)))
}
