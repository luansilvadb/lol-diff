//! An effect nobody wrote a recipe for, read from what its sentences say and, for the numbers no
//! sentence explains, from what the text's tags say each one means. It is a fair guess, never a
//! certainty, so every one is listed for review.

use std::cell::RefCell;
use std::collections::BTreeSet;

use gamedata::gear::{DamageFilter, Effect, On, Trigger};
use gamedata::kit::{BoostStat, Factor, Formula, HitKind, Scope, Stat, StatRef};

use crate::calc::{constant, factor, mul};
use crate::make::{boost, damage, hit, on_hit, run, shield, slow, Out, PieceExt, Read, Reader, Subject};
use crate::phrases::{self, with_missing_health, Links, Shown};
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
fn trigger_of(reader: &Reader, links: &Links, active: bool) -> Trigger {
    let text = plain(reader.text).to_lowercase();
    let every = links.every.as_ref().and_then(|every| every.number(reader).ok()).filter(|every| *every >= 1.0);
    if active {
        Trigger::Active
    } else if let Some(every) = every {
        Trigger::NthAttack { every: every.round() as u8 }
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

struct Text<'a> {
    reader: &'a Reader<'a>,
    links: Links,
    trigger: Trigger,
}

impl Text<'_> {
    fn speed(&self, amount: Formula) -> Read<Effect> {
        // A share is under one; a flat speed never is.
        let share = amount.value(1, 1, &|_| 0.0).abs() < 1.0;
        let stat = if share { BoostStat::MoveSpeed } else { BoostStat::FlatMoveSpeed };
        let seconds = self.links.speed_lasts.as_ref().map(|lasts| lasts.number(self.reader)).transpose()?;
        Ok(boost(stat, amount, seconds))
    }

    fn given(&self, tag: &str, amount: Formula, source: &str) -> Option<Read<Effect>> {
        if tag == "speed" {
            return Some(self.speed(amount));
        }
        let kind = kind_of(tag)?;
        let found = hit(kind, amount, source);
        Some(Ok(match kind {
            HitKind::Shield => shield(found, DamageFilter::All, None),
            HitKind::Physical | HitKind::Magic | HitKind::True if self.trigger == Trigger::Attack => on_hit(found),
            _ => damage(found),
        }))
    }

    fn amount(&self, name: &str) -> Read<Formula> {
        if let Some(ratio) = self.links.of_damage.iter().find(|shown| shown.name() == name) {
            let dealt = StatRef { stat: Stat::DamageDealt, scope: Scope::Total, target: false };
            return Ok(mul(ratio.read(self.reader)?, factor(Factor::Stat(dealt))));
        }
        if self.reader.record.calc(name).is_some() {
            self.reader.calc(name)
        } else {
            self.reader.num(name)
        }
    }

    // What one marker gives; the low end of a range brings the rest of it along.
    fn effects(&self, marker: &Marker) -> Vec<Read<Effect>> {
        let Some(tag) = marker.tag.as_deref() else { return Vec::new() };
        let ends = |end: &Shown| end.name() == marker.name;
        if self.links.ranges.iter().any(|(_, high)| ends(high)) {
            return Vec::new();
        }
        let give = |amount: Read<Formula>| match amount {
            Ok(amount) => self.given(tag, amount, &marker.name),
            // Only a number whose tag means something is missed.
            Err(why) => (tag == "speed" || kind_of(tag).is_some()).then_some(Err(why)),
        };
        let more = self.links.ranges.iter().find(|(low, _)| ends(low)).map(|(low, high)| {
            let (low, high) = (low.read(self.reader)?, high.read(self.reader)?);
            with_missing_health(self.reader, &low, &high)
        });
        give(self.amount(&marker.name)).into_iter().chain(more.and_then(give)).collect()
    }

    fn slow(&self) -> Option<Read<Effect>> {
        let (strength, lasts) = self.links.slow.as_ref()?;
        let both = strength.number(self.reader).and_then(|share| Ok((share, lasts.number(self.reader)?)));
        Some(both.map(|(share, seconds)| slow(share, seconds)))
    }
}

fn for_owner(effect: &Effect) -> bool {
    matches!(effect, Effect::Boost(_) | Effect::Shield { .. })
}

fn understood(reader: &Reader, active: bool, out: &mut Out) -> Read<()> {
    let told = phrases::read(reader, out);
    let links = Links::of(reader.text);
    let text = Text { reader, trigger: trigger_of(reader, &links, active), links };
    let tagged = markers(reader.text).into_iter().filter(|marker| !told.contains(&marker.name));
    let found = tagged.flat_map(|marker| text.effects(&marker)).chain(text.slow());
    let (mut own, mut theirs) = (Vec::new(), Vec::new());
    for effect in found {
        match effect {
            Ok(effect) if for_owner(&effect) => own.push(effect),
            Ok(effect) => theirs.push(effect),
            Err(why) => out.unresolved(reader.name, &why),
        }
    }
    if matches!(text.trigger, Trigger::NthAttack { .. }) && plain(reader.text).to_lowercase().contains("on-hit") {
        out.review(format!("{}: only attacks are counted, not the abilities that apply on-hit effects", reader.name));
    }
    if own.is_empty() && theirs.is_empty() && told.is_empty() {
        return Err("a new effect whose text says nothing the reader understands".to_string());
    }
    let cooldown = reader.opt("Cooldown");
    for (on, effects) in [(On::Target, theirs), (On::Owner, own)] {
        if effects.is_empty() {
            continue;
        }
        let piece = out.piece(reader.name, text.trigger, on, effects);
        if let Some(seconds) = cooldown {
            piece.cooldown(constant(seconds));
        }
        piece.active = active;
    }
    Ok(())
}

/// The recipe of an effect whose text was checked by hand to say all it does.
pub fn told(r: &Reader, out: &mut Out) -> Read<()> {
    understood(r, false, out)
}

/// `note` says why it is up for review.
pub fn read(subject: Subject, active: bool, note: &str, used: &RefCell<BTreeSet<String>>, out: &mut Out) {
    let note = note.to_string();
    run(subject, used, out, &move |reader, out| {
        understood(reader, active, out)?;
        out.review(format!("{}: {note}", reader.name));
        Ok(())
    });
}

/// Why an effect without a recipe is up for review.
pub const NEW: &str = "a new effect, read from the tags of its text";
