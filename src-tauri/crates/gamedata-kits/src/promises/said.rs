//! The official words of every key and form of a champion, as the reading of its sheet takes them.

use gamedata::kit::Slot;
use serde_json::Value as Json;

use crate::game::{Records, Spell};
use crate::strings::Strings;
use crate::{complement, sheet};

/// What the game says of one key, or of one of its forms.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub slot: Slot,
    /// The name of a second form's spell; None for the default one.
    pub form: Option<String>,
    pub words: String,
}

/// The words of the champion whose file this is; empty where the file has no record to read.
pub fn said(alias: &str, file: &Json, strings: &Strings) -> Vec<Said> {
    let Some(records) = Records::read(alias, file) else {
        return Vec::new();
    };
    let one = |spell: Spell, slot: Slot, form: Option<String>| {
        let (words, _) = sheet::tooltip(strings, spell);
        (!words.is_empty()).then_some(Said { slot, form, words })
    };
    let mut all: Vec<Said> = Vec::new();
    all.extend(records.passive().and_then(|spell| one(spell, Slot::P, None)));
    let keys = [Slot::Q, Slot::W, Slot::E, Slot::R];
    all.extend(keys.into_iter().zip(records.slots()).filter_map(|(slot, spell)| one(spell, slot, None)));
    let (forms, _) = sheet::forms::forms(&records);
    all.extend(forms.into_iter().filter_map(|f| one(f.spell, f.slot, Some(f.name))));
    for (slot, name) in complement::forms(alias) {
        all.extend(records.named(name).and_then(|spell| one(spell, slot, Some(name.to_string()))));
    }
    all
}
