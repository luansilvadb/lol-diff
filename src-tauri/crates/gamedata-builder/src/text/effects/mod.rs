//! The full item effects with their numbers. Data Dragon's item texts leave most numbers out,
//! so the effects come from Meraki Analytics (wiki markup, English only): as plain text for the
//! player, and as the few numbers the engine scores items with. Riot's own stats and texts stay
//! the source of everything else: Meraki can lag a patch behind.

mod flags;
mod values;

use gamedata::{ItemEffectText, OrderedMap};

pub use flags::refine_flags;

use super::wiki_to_plain;
use crate::js;
use crate::model::{MerakiEffect, MerakiItem};

fn texts_of(list: Option<&Vec<MerakiEffect>>, active: bool) -> impl Iterator<Item = ItemEffectText> + '_ {
    list.into_iter().flatten().map(move |effect| ItemEffectText {
        name: effect.name.clone().unwrap_or_default(),
        text: wiki_to_plain(effect.effects.as_deref().unwrap_or("")),
        active: active.then_some(true),
    })
}

/// The passives, then the actives, without the ones that say nothing.
pub fn effect_texts(item: Option<&MerakiItem>) -> Vec<ItemEffectText> {
    let Some(item) = item else { return Vec::new() };
    let all = texts_of(item.passives.as_ref(), false).chain(texts_of(item.active.as_ref(), true));
    all.filter(|effect| !effect.text.is_empty()).collect()
}

/// The numbers of an item: the strongest of each kind over its effects. Keys as in
/// `ItemFeatures::values`.
pub fn effect_values(effects: &[ItemEffectText]) -> OrderedMap<f64> {
    let mut out: OrderedMap<f64> = OrderedMap::new();
    for effect in effects {
        for (key, value) in values::values_of(effect) {
            // `out[k] || 0`: a NaN read earlier counts as nothing.
            let current = out.get(key).copied().filter(|v| !v.is_nan()).unwrap_or(0.0);
            out.insert(key.to_string(), js::round(js::max(current, value) * 100.0) / 100.0);
        }
    }
    out
}
