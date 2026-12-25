//! An effect nobody wrote a recipe for, read from what its text's tags say each number means. It
//! is a fair guess, never a certainty, so every one is listed for review.

use std::cell::RefCell;
use std::collections::BTreeSet;

use gamedata::gear::{Effect, On, Trigger};
use gamedata::kit::{BoostStat, HitKind};

use crate::calc::constant;
use crate::make::{boost, damage, hit, on_hit, run, shield, Out, PieceExt, Read, Reader, Subject};
use crate::text::{markers, plain, Marker};

fn kind_of(tag: &str) -> Option<HitKind> {
    match tag {
        "magicdamage" => Some(HitKind::Magic),
        "physicaldamage" => Some(HitKind::Physical),
        "truedamage" => Some(HitKind::True),
        "healing" => Some(HitKind::Heal),
        "shield" => Some(HitKind::Shield),
        _ => None,
    }
}

// When the text says it happens. The first words that match win.
fn trigger_of(text: &str, active: bool) -> Trigger {
    let text = plain(text).to_lowercase();
    if active {
        Trigger::Active
    } else if text.contains("on-hit") || text.starts_with("attacks") {
        Trigger::Attack
    } else if text.contains("abilit") {
        Trigger::AbilityHit
    } else if text.contains("taking damage") {
        Trigger::DamageTaken
    } else {
        Trigger::Damage
    }
}

fn effect_of(reader: &Reader, marker: &Marker, trigger: Trigger) -> Option<Read<Effect>> {
    let tag = marker.tag.as_deref()?;
    let value =
        if reader.record.calc(&marker.name).is_some() { reader.calc(&marker.name) } else { reader.num(&marker.name) };
    if tag == "speed" {
        return Some(value.map(|amount| {
            // A share is under one; a flat speed never is.
            let share = amount.value(1, 1, &|_| 0.0).abs() < 1.0;
            let stat = if share { BoostStat::MoveSpeed } else { BoostStat::FlatMoveSpeed };
            boost(stat, amount, None)
        }));
    }
    let kind = kind_of(tag)?;
    Some(value.map(|amount| {
        let found = hit(kind, amount, &marker.name);
        match kind {
            HitKind::Shield => shield(found, gamedata::gear::DamageFilter::All, None),
            HitKind::Physical | HitKind::Magic | HitKind::True if trigger == Trigger::Attack => on_hit(found),
            _ => damage(found),
        }
    }))
}

// The tags of the text as one piece.
fn tagged(reader: &Reader, active: bool, out: &mut Out) {
    let trigger = trigger_of(reader.text, active);
    let mut effects = Vec::new();
    for marker in markers(reader.text) {
        match effect_of(reader, &marker, trigger) {
            Some(Ok(effect)) => effects.push(effect),
            Some(Err(why)) => out.unresolved(reader.name, &why),
            None => {}
        }
    }
    if effects.is_empty() {
        out.unresolved(reader.name, "a new effect whose text says nothing the reader understands");
        return;
    }
    out.review(format!("{}: a new effect, read from the tags of its text", reader.name));
    let own = matches!(effects.first(), Some(Effect::Boost(_) | Effect::Shield { .. }));
    let on = if own { On::Owner } else { On::Target };
    let cooldown = reader.opt("Cooldown");
    let piece = out.piece(reader.name, trigger, on, effects);
    if let Some(seconds) = cooldown {
        piece.cooldown(constant(seconds));
    }
    piece.active = active;
}

pub fn read(subject: Subject, active: bool, used: &RefCell<BTreeSet<String>>, out: &mut Out) {
    run(subject, used, out, &move |reader, out| {
        tagged(reader, active, out);
        Ok(())
    });
}
