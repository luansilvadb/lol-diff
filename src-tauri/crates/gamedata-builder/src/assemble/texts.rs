//! The translated texts of one app language.

use std::collections::BTreeMap;

use gamedata::{
    ChampionTexts, DbTexts, Item, ItemEffectText, ItemText, OrderedMap, PassiveText, RuneText, SpellText, SummonerText,
};

use crate::model::{DdChampion, Locale};
use crate::text::{plain, sanitize_html};
use crate::{js, Error, Result};

pub fn champion_texts(champion: &DdChampion) -> ChampionTexts {
    ChampionTexts {
        name: champion.name.clone(),
        title: champion.title.clone(),
        blurb: plain(&champion.blurb),
        allytips: champion.allytips.clone().unwrap_or_default(),
        enemytips: champion.enemytips.clone().unwrap_or_default(),
        passive: PassiveText { name: champion.passive.name.clone(), description: plain(&champion.passive.description) },
        spells: champion
            .spells
            .iter()
            .map(|spell| SpellText {
                name: spell.name.clone(),
                description: plain(&spell.description),
                cost_type: plain(spell.cost_type.as_deref().unwrap_or("")),
            })
            .collect(),
    }
}

/// `en` fills in what the locale of `raw` lacks. `effects` are those of this language.
pub fn texts_of(
    raw: &Locale,
    en: &Locale,
    champion_ids: &[&String],
    items: &[Item],
    effects: Option<&BTreeMap<u32, Vec<ItemEffectText>>>,
) -> Result<DbTexts> {
    let mut texts = DbTexts::default();
    for tree in &raw.runes {
        texts.runes.insert(tree.id, RuneText { name: tree.name.clone(), description: None });
        for rune in tree.slots.iter().flat_map(|slot| &slot.runes) {
            let description = Some(sanitize_html(rune.short_desc.as_deref().unwrap_or("")));
            texts.runes.insert(rune.id, RuneText { name: rune.name.clone(), description });
        }
    }
    let mut summoners = OrderedMap::new();
    for (_, spell) in js::entries(&raw.summoners) {
        let description = plain(spell.description.as_deref().unwrap_or(""));
        summoners.insert(spell.key.clone(), SummonerText { name: spell.name.clone(), description });
    }
    // Keyed by number here, so listed in numeric order rather than in the order of the names.
    texts.summoners = js::entries(&summoners).into_iter().map(|(key, text)| (key.clone(), text.clone())).collect();
    for &id in champion_ids {
        let champion = raw.champions.get(id).or_else(|| en.champions.get(id));
        let champion = champion.ok_or_else(|| Error::Data(format!("no texts for champion {id}")))?;
        texts.champions.insert(id.clone(), champion_texts(champion));
    }
    for item in items {
        let id = item.id.to_string();
        let source = raw.items.get(&id).or_else(|| en.items.get(&id));
        let source = source.ok_or_else(|| Error::Data(format!("no texts for item {id}")))?;
        let text = ItemText {
            name: source.name.clone(),
            plaintext: plain(source.plaintext.as_deref().unwrap_or("")),
            description: sanitize_html(source.description.as_deref().unwrap_or("")),
            effects: effects.and_then(|effects| effects.get(&item.id)).cloned(),
        };
        texts.items.insert(item.id, text);
    }
    Ok(texts)
}
