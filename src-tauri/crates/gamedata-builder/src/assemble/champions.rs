//! Data Dragon champions plus the fork's positions, archetypes and ability scaling and the game's
//! profile and pick rates, as the app's language-independent champion records.

use gamedata::{Champion, ChampionSpell, OrderedMap};
use lazy_regex::regex;

use super::positions::positions;
use super::profile::{attack_type, damage_type, ratings};
use crate::model::{DdChampion, DdSpell, GameChampion, MerakiChampion};
use crate::{js, text, Error, Result};

const SPELL_KEYS: [&str; 4] = ["Q", "W", "E", "R"];

fn spell(spell: &DdSpell, key: &str) -> ChampionSpell {
    let labels = spell.leveltip.as_ref().and_then(|tip| tip.label.as_deref()).unwrap_or_default();
    let placeholder = regex!(r"@[^@]+@[\s\x{FEFF}--\x{85}]*");
    ChampionSpell {
        key: key.to_string(),
        cooldown: spell.cooldown_burn.clone(),
        cost: spell.cost_burn.clone(),
        range: spell.range_burn.clone(),
        maxrank: spell.maxrank,
        icon: format!("img/spell/{}", spell.image.full),
        labels: labels.iter().map(|label| js::trim(&placeholder.replace_all(label, "")).to_string()).collect(),
    }
}

/// Each of `meraki`, `game` and `rates` is None for a champion that source does not list.
pub fn champion(
    en: &DdChampion,
    meraki: Option<&MerakiChampion>,
    game: Option<&GameChampion>,
    rates: Option<&OrderedMap<f64>>,
) -> Result<Champion> {
    let key = en.key.parse().map_err(|_| Error::Data(format!("champion {}: key \"{}\" is not a number", en.id, en.key)))?;
    if en.spells.len() > SPELL_KEYS.len() {
        return Err(Error::Data(format!("champion {}: {} spells", en.id, en.spells.len())));
    }
    let (positions, position_rates) = positions(en, meraki, rates);
    Ok(Champion {
        id: en.id.clone(),
        key,
        tags: en.tags.clone(),
        resource: meraki.map_or_else(|| if en.partype == "Mana" { "MANA" } else { "NONE" }.into(), |m| m.resource.clone()),
        info: en.info.clone(),
        stats: en.stats.clone(),
        positions,
        position_rates,
        archetypes: meraki.map_or_else(|| en.tags.iter().map(|tag| tag.to_uppercase()).collect(), |m| m.roles.clone()),
        attack_type: attack_type(en, game),
        damage_type: damage_type(en, meraki, game),
        ratings: ratings(en, game),
        passive_icon: format!("img/passive/{}", en.passive.image.full),
        spells: en.spells.iter().zip(SPELL_KEYS).map(|(s, key)| spell(s, key)).collect(),
        traits: text::champion_traits(en),
        scaling: text::champion_scaling(meraki),
        icon: format!("img/champion/{}.png", en.id),
    })
}
