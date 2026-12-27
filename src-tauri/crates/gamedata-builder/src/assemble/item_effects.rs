//! What the game's files say of one shop item: its effects in every language, and the numbers and
//! flags the recommendations score it with.

use std::collections::HashMap;

use gamedata::{ItemEffectText, ItemFeatures, DATA_LOCALES, FALLBACK_LOCALE};

use super::item_tally::Tally;
use crate::model::{GameItem, GameItems, StringTable};
use crate::text::{self, Unsolved};

/// What one language's tooltip says of an item; None where it cannot be read.
pub(super) struct Told {
    pub effects: Option<Vec<ItemEffectText>>,
    /// Its passives and actives in the game's markup, numbers filled in.
    pub passives: Option<String>,
}

/// Per app language, in the order of `GameItems::strings`; empty when the game's files lack the item.
pub(super) type Effects = Vec<(&'static str, Told)>;

/// The composed tooltip of an item in one language, with the table it came from.
struct Tooltip<'a> {
    lang: &'static str,
    table: &'a StringTable,
    composed: &'a str,
}

// The record and its tooltip in every language; None when the files lack one.
fn found<'a>(
    record: Option<&'a GameItem>,
    strings: &'a [(&'static str, StringTable)],
) -> Option<(&'a GameItem, Vec<Tooltip<'a>>)> {
    let record = record?;
    let key = record.client.shop_tooltip.as_deref()?;
    let tooltip = |(lang, table): &'a (&'static str, StringTable)| {
        Some(Tooltip { lang, table, composed: table.get(key)? })
    };
    let tooltips = strings.iter().map(tooltip).collect::<Option<_>>()?;
    Some((record, tooltips))
}

// The numbers and flags are read from the English text, whatever the app's language.
fn score(features: &mut ItemFeatures, composed: &str, record: &GameItem, table: &StringTable) -> Vec<Unsolved> {
    let (effects, unsolved) = text::effect_markup(composed, record, table);
    // Without effects there is nothing that says more than Riot's description.
    if effects.iter().any(|effect| !effect.text.trim().is_empty()) {
        let values = text::effect_values(&effects);
        features.flags = text::refine_flags(&features.flags, &effects, &values);
        features.values = (!values.is_empty()).then_some(values);
    }
    unsolved
}

fn is_english(lang: &str) -> bool {
    DATA_LOCALES.iter().any(|&(app, locale)| app == lang && locale == FALLBACK_LOCALE)
}

/// Fills `features` and gives the effects; `tally` counts what the files lack. `label` names the
/// item in the warnings.
pub(super) fn read(
    label: &str,
    features: &mut ItemFeatures,
    id: &str,
    records: &HashMap<String, GameItem>,
    game: &GameItems,
    tally: &mut Tally,
) -> Effects {
    let Some((record, tooltips)) = found(records.get(id), &game.strings) else {
        tally.missing(label);
        return Vec::new();
    };
    let mut effects = Vec::new();
    for Tooltip { lang, table, composed } in tooltips {
        if is_english(lang) {
            tally.unsolved(label, "values", &score(features, composed, record, table));
        }
        let texts = text::effect_texts(composed, record, table, lang);
        let texts = texts.map_err(|why| tally.unsolved(label, &format!("{lang} effects"), &[why])).ok();
        // A tooltip that cannot be read was tallied just above.
        let passives = text::tooltip_passives(composed, record, table, lang).ok();
        effects.push((lang, Told { effects: texts, passives }));
    }
    effects
}
