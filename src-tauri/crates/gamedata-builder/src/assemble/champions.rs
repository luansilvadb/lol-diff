//! The client's champion files and the game's records, plus the fork's positions, archetypes and
//! ability scaling and the pick rates, as the app's language-independent champion records.

use gamedata::{Champion, ChampionSpell, OrderedMap};

use super::positions::positions;
use super::profile::{attack_type, damage_type, ratings};
use crate::model::{ClientChampion, ClientSpell, MerakiChampion, SourceChampion, SpellRecord, StringTable};
use crate::{text, Error, Result};

const SPELL_KEYS: [&str; 4] = ["Q", "W", "E", "R"];

fn spell(spell: &ClientSpell, record: &SpellRecord, key: &str, labels: Vec<String>) -> ChampionSpell {
    let ranks = record.max_rank;
    ChampionSpell {
        key: key.to_string(),
        cooldown: text::by_rank(&spell.cooldown_coefficients, ranks),
        cost: text::by_rank(&spell.cost_coefficients, ranks),
        range: text::by_rank(&spell.range, ranks),
        maxrank: ranks,
        icon: format!("img/spell/{}.png", record.name),
        labels,
    }
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

// The path of the passive's picture. The record names the file in lower case; the client's path
// keeps the capitals when it names the same file.
fn passive_icon(record: &str, client: &str) -> String {
    let stem = |path: &str| {
        let file = path.rsplit('/').next().unwrap_or(path);
        file.rsplit_once('.').map_or(file, |(stem, _)| stem).to_string()
    };
    let (record, client) = (stem(record), stem(client));
    let name = if client.eq_ignore_ascii_case(&record) { client } else { record };
    format!("img/passive/{name}.png")
}

/// The sources of one champion. `meraki` and `rates` are None for a champion they do not list.
pub struct ChampionSources<'a> {
    pub champion: &'a SourceChampion,
    pub english: &'a ClientChampion,
    pub meraki: Option<&'a MerakiChampion>,
    pub rates: Option<&'a OrderedMap<f64>>,
    /// The English strings, which name what spells gain with each rank.
    pub strings: &'a StringTable,
}

pub fn champion(sources: &ChampionSources, warnings: &mut Vec<String>) -> Result<Champion> {
    let ChampionSources { champion, english, meraki, rates, strings } = *sources;
    let record = &champion.record;
    let id = &champion.id;
    if english.spells.len() != record.spells.len() || record.spells.len() > SPELL_KEYS.len() {
        let (listed, recorded) = (english.spells.len(), record.spells.len());
        return Err(Error::Data(format!("champion {id}: {listed} spells in the client, {recorded} in the game")));
    }
    let tags: Vec<String> = english.roles.iter().map(|role| capitalized(role)).collect();
    let stat = |name: &str| record.stats.get(name).copied().unwrap_or(0.0);
    let (positions, position_rates) = positions(&tags, meraki, rates);
    let mut spells = Vec::new();
    for ((found, recorded), key) in english.spells.iter().zip(&record.spells).zip(SPELL_KEYS) {
        let mut missing = Vec::new();
        let labels = text::level_labels(&recorded.rows, strings, &mut missing);
        warnings.extend(missing.into_iter().map(|name| format!("champion {id} {key}: the game has no text {name}")));
        spells.push(spell(found, recorded, key, labels));
    }
    Ok(Champion {
        id: id.clone(),
        key: champion.key,
        resource: meraki.map_or_else(|| if stat("mp") > 0.0 { "MANA" } else { "NONE" }.into(), |m| m.resource.clone()),
        info: record.info.clone(),
        stats: record.stats.clone(),
        positions,
        position_rates,
        archetypes: meraki.map_or_else(|| tags.iter().map(|tag| tag.to_uppercase()).collect(), |m| m.roles.clone()),
        attack_type: attack_type(english),
        damage_type: damage_type(&record.info, meraki, english),
        ratings: ratings(english),
        passive_icon: passive_icon(&record.passive_icon, &english.passive.ability_icon_path),
        spells,
        traits: text::champion_traits(english, &record.spells, stat("attackrange")),
        scaling: text::champion_scaling(meraki),
        icon: format!("img/champion/{id}.png"),
        tags,
    })
}
