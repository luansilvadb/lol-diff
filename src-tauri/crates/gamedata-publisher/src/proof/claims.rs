//! What each promise of the words is held against: the part of the sheet the words speak of, so
//! that what one effect or one form does never stands for what another one lacks.

use std::collections::{BTreeMap, BTreeSet};

use gamedata::kit::Slot;
use gamedata::kit_key;
use serde_json::Value;

use super::atoms::Atoms;
use super::champion::of_key;
use super::gear::alike;
use super::Base;

/// The atoms an effect of gear answers with: those of the pieces under its name, and only where
/// no piece has it, those that no other effect claims.
pub(super) fn of_effect(effects: &[(String, String)], held: &BTreeMap<String, Atoms>, effect: &str) -> Atoms {
    let named = held.keys().any(|name| alike(effect, name));
    let wanted = |name: &str| {
        if named {
            alike(effect, name)
        } else {
            !effects.iter().any(|(other, _)| alike(other, name))
        }
    };
    held.iter().filter(|(name, _)| wanted(name)).flat_map(|(_, atoms)| atoms.iter().cloned()).collect()
}

/// The form the words speak of, the default one being `Some(None)`; None is the key as a whole.
pub(super) type Form<'a> = Option<Option<&'a str>>;

fn short_text<'a>(base: &'a Base, id: &str, slot: Slot) -> Option<&'a String> {
    let texts = base.parts.english.champions.get(id)?;
    match slot {
        Slot::P => Some(&texts.passive.description),
        Slot::Q => texts.spells.first().map(|spell| &spell.description),
        Slot::W => texts.spells.get(1).map(|spell| &spell.description),
        Slot::E => texts.spells.get(2).map(|spell| &spell.description),
        Slot::R => texts.spells.get(3).map(|spell| &spell.description),
    }
}

/// Whether the words of `form` speak of the pieces of `other`: their own, and from the default text
/// those of a form the game gives no words of its own, which nothing else describes.
pub(super) fn speaks_of(said: &[(Form, String)], form: Option<&str>, other: Option<&str>) -> bool {
    other == form || (form.is_none() && !said.iter().any(|(known, _)| *known == Some(other)))
}

/// The words of one key: the tooltips where there are any, each form's apart, and the short text
/// every database carries, which speaks of the key as a whole.
pub(super) fn words<'a>(base: &Base, id: &str, slot: Slot, kit: &'a Value, key: &'a str) -> Vec<(Form<'a>, String)> {
    let forms: BTreeSet<Option<&str>> = of_key(kit, key).map(|a| a.get("form").and_then(Value::as_str)).collect();
    let mut said: BTreeMap<Form, Vec<&str>> = BTreeMap::new();
    let full = base.words.get(&kit_key(id)).into_iter().flatten().filter(|one| one.slot == slot);
    for one in full {
        let form = forms.iter().copied().find(|form| forms.len() > 1 && *form == one.form.as_deref());
        said.entry(form).or_default().push(&one.words);
    }
    if let Some(short) = short_text(base, id, slot) {
        said.entry(None).or_default().push(short);
    }
    said.into_iter().map(|(form, words)| (form, words.join("<br><br>"))).collect()
}
