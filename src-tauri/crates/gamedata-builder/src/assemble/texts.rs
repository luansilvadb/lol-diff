//! The translated texts of one app language.

use std::collections::BTreeMap;

use gamedata::{
    ChampionTexts, DbTexts, Item, ItemEffectText, ItemText, OrderedMap, PassiveText, RuneText, SpellText, SummonerText,
};

use super::runes::SHARD_ROW;
use super::spell_cost;
use crate::model::{ClientChampion, ClientFiles, SourceChampion, StringTable};
use crate::text::{blurb, champion_tips, plain, sanitize_html, tidy};
use crate::{js, Error, Result};

/// The id of `source` also names the champion's tips in the strings.
pub fn champion_texts(
    source: &SourceChampion,
    champion: &ClientChampion,
    strings: &StringTable,
    lang: &str,
) -> ChampionTexts {
    let (allytips, enemytips) = champion_tips(strings, &source.id);
    ChampionTexts {
        name: champion.name.clone(),
        title: champion.title.clone(),
        blurb: blurb(&champion.short_bio),
        allytips,
        enemytips,
        passive: PassiveText { name: champion.passive.name.clone(), description: plain(&champion.passive.description) },
        spells: champion
            .spells
            .iter()
            .enumerate()
            .map(|(slot, spell)| SpellText {
                name: spell.name.clone(),
                description: plain(&spell.description),
                cost_type: spell_cost::told(&source.record, slot, spell, strings, lang),
            })
            .collect(),
    }
}

/// What the texts of one language come from.
pub struct Language<'a> {
    /// The app language, which the numbers filled into texts are written in.
    pub lang: &'a str,
    /// The language's client files, and its champions.
    pub files: &'a ClientFiles,
    pub champions: &'a std::collections::HashMap<String, ClientChampion>,
    pub strings: &'a StringTable,
}

/// `english` fills in what `language` lacks. `effects` are those of this language.
pub fn texts_of(
    language: &Language,
    english: &Language,
    champions: &[SourceChampion],
    items: &[Item],
    effects: Option<&BTreeMap<u32, Vec<ItemEffectText>>>,
) -> Result<DbTexts> {
    let mut texts = DbTexts::default();
    for style in &language.files.styles {
        texts.runes.insert(style.id, RuneText { name: style.name.clone(), description: None });
        // The stat shards of the other rows have no text of their own here.
        for id in style.slots.iter().filter(|slot| slot.kind != SHARD_ROW).flat_map(|slot| &slot.perks) {
            let Some(rune) = language.files.perks.get(id).or_else(|| english.files.perks.get(id)) else { continue };
            let description = Some(sanitize_html(&rune.short_desc));
            texts.runes.insert(rune.id, RuneText { name: rune.name.clone(), description });
        }
    }
    let mut summoners = OrderedMap::new();
    // Every mode's spells, not only the rift's: a match from another mode still shows them. The
    // client's list also has empty slots, which no mode offers.
    for spell in language.files.summoners.iter().filter(|s| !s.name.is_empty() && !s.game_modes.is_empty()) {
        let text = SummonerText { name: spell.name.clone(), description: plain(&spell.description) };
        summoners.insert(spell.id.to_string(), text);
    }
    // Keyed by number, so listed in numeric order rather than in the order of the file.
    texts.summoners = js::entries(&summoners).into_iter().map(|(key, text)| (key.clone(), text.clone())).collect();
    for source in champions {
        let id = &source.id;
        let (found, strings, lang) = match language.champions.get(id) {
            Some(found) => (Some(found), language.strings, language.lang),
            None => (english.champions.get(id), english.strings, english.lang),
        };
        let found = found.ok_or_else(|| Error::Data(format!("no texts for champion {id}")))?;
        texts.champions.insert(id.clone(), champion_texts(source, found, strings, lang));
    }
    for item in items {
        let found = language.files.items.get(&item.id).or_else(|| english.files.items.get(&item.id));
        let found = found.ok_or_else(|| Error::Data(format!("no texts for item {}", item.id)))?;
        let plaintext = language.strings.get(&format!("game_item_plaintext_{}", item.id)).unwrap_or_default();
        let text = ItemText {
            name: found.name.clone(),
            plaintext: plain(plaintext),
            description: sanitize_html(&tidy(&found.description)),
            effects: effects.and_then(|effects| effects.get(&item.id)).cloned(),
        };
        texts.items.insert(item.id, text);
    }
    Ok(texts)
}
