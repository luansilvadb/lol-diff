//! The effects of one item, read from the game's record and strings: as text for the player in
//! each language, and as markup with its numbers apart for `text::effects`.

mod amount;
mod calc;
mod format;
mod unsolved;
mod hash;
mod levels;
mod lookup;
mod marker;
mod node;
mod parts;
mod render;
mod sections;
mod template;
mod words;

use gamedata::ItemEffectText;

pub use amount::{Amount, Scope, Span, Stat, Term, Value};
pub use hash::hashed;
pub use unsolved::Unsolved;

use crate::model::{GameItem, StringTable};

/// An effect with its markup kept and each number set apart: `#3` is `values[3]`.
pub struct Markup {
    pub name: String,
    pub text: String,
    pub values: Vec<Value>,
}

/// What the marker of a text comes to in `record`, in the words of `lang`; None where the game gives
/// nothing for it.
pub fn figure(record: &GameItem, name: &str, lang: &str) -> Option<String> {
    let value = marker::value(record, name).ok().filter(|value| !value.is_nothing())?;
    Some(format::value(&value, "", words::words(lang)))
}

/// The effect sections of the composed tooltip, with every `{{ }}` filled in.
fn blocks(composed: &str, table: &StringTable) -> Result<Vec<sections::Block>, Unsolved> {
    let mut blocks = Vec::new();
    for section in sections::effect_sections(composed)? {
        blocks.extend(sections::blocks(&template::expand(section, table)?));
    }
    Ok(blocks)
}

/// The passives, then the actives, in the words of `lang`.
pub fn effect_texts(
    composed: &str,
    record: &GameItem,
    table: &StringTable,
    lang: &str,
) -> Result<Vec<ItemEffectText>, Unsolved> {
    let words = words::words(lang);
    let mut effects = Vec::new();
    for block in blocks(composed, table)? {
        let text = render::render(&block.text, record, words)?;
        if !text.is_empty() {
            effects.push(ItemEffectText { name: block.name, text, active: block.active.then_some(true) });
        }
    }
    Ok(effects)
}

/// The passives and actives of the composed tooltip in the game's own markup, numbers filled in.
pub fn tooltip_passives(
    composed: &str,
    record: &GameItem,
    table: &StringTable,
    lang: &str,
) -> Result<String, Unsolved> {
    let words = words::words(lang);
    let mut told = Vec::new();
    for section in sections::effect_sections(composed)? {
        let text = render::render_markup(&template::expand(section, table)?, record, words)?;
        if !text.is_empty() {
            told.push(text);
        }
    }
    Ok(told.join("<br><br>"))
}

// A number that cannot be worked out stays as its marker, which no rule reads as one.
fn markup(block: sections::Block, record: &GameItem, unsolved: &mut Vec<Unsolved>) -> Markup {
    let mut values = Vec::new();
    let text = render::markers(&block.text, |name, unit| {
        Ok(match marker::value(record, name) {
            Ok(value) => {
                // A formula shown as a percentage writes no sign of its own.
                let sign = if value.melee.percent && unit.is_empty() { "%" } else { unit };
                values.push(value);
                format!("#{}{sign}", values.len() - 1)
            }
            Err(why) => {
                unsolved.push(why);
                format!("@{name}@{unit}")
            }
        })
    });
    Markup { name: block.name, text: text.unwrap_or_default(), values }
}

/// The effects for the rules that score them, with what of them is unsolved.
pub fn effect_markup(composed: &str, record: &GameItem, table: &StringTable) -> (Vec<Markup>, Vec<Unsolved>) {
    let mut unsolved = Vec::new();
    let markups = match blocks(composed, table) {
        Ok(blocks) => blocks.into_iter().map(|block| markup(block, record, &mut unsolved)).collect(),
        Err(why) => {
            unsolved.push(why);
            Vec::new()
        }
    };
    (markups, unsolved)
}
