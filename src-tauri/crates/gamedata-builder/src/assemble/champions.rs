//! Data Dragon champions plus Meraki's positions, archetypes and ratings, as the app's
//! language-independent champion records.

use gamedata::{Champion, ChampionSpell, DamageType, OrderedMap};
use lazy_regex::regex;

use super::positions::positions;
use crate::model::{AttributeRatings, DdChampion, DdSpell, MerakiChampion, Rate};
use crate::{js, text, Error, Result};

const SPELL_KEYS: [&str; 4] = ["Q", "W", "E", "R"];

// NaN for a score Data Dragon does not give: comparisons with it are false, as with `undefined`.
fn info(en: &DdChampion, name: &str) -> f64 {
    en.info.get(name).copied().unwrap_or(f64::NAN)
}

fn damage_type(en: &DdChampion, meraki: Option<&MerakiChampion>) -> DamageType {
    let magic = match meraki.and_then(|m| m.adaptive_type.as_deref()).filter(|kind| !kind.is_empty()) {
        Some(kind) => kind == "MAGIC_DAMAGE",
        None => info(en, "magic") > info(en, "attack"),
    };
    if magic {
        DamageType::Ap
    } else {
        DamageType::Ad
    }
}

// Meraki's ratings; for a missing one, Data Dragon's score where it has one, else a middling 2.
fn ratings(en: &DdChampion, meraki: Option<&MerakiChampion>) -> OrderedMap<f64> {
    let none = AttributeRatings::default();
    let given = meraki.and_then(|m| m.attribute_ratings.as_ref()).unwrap_or(&none);
    let scaled = |score: f64| (score / 3.4).ceil();
    // The TypeScript uses `||`: a 0 counts as missing too.
    let or = |value: Option<f64>, fallback: f64| value.filter(|v| *v != 0.0).unwrap_or(fallback);
    [
        ("damage", or(given.damage, scaled(js::max(info(en, "attack"), info(en, "magic"))))),
        ("toughness", or(given.toughness, scaled(info(en, "defense")))),
        ("control", or(given.control, 2.0)),
        ("mobility", or(given.mobility, 2.0)),
        ("utility", or(given.utility, 2.0)),
        ("difficulty", or(given.difficulty, scaled(info(en, "difficulty")))),
    ]
    .map(|(name, value)| (name.to_string(), value))
    .into_iter()
    .collect()
}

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

/// `meraki` and `rates` are None for a champion Meraki does not list.
pub fn champion(en: &DdChampion, meraki: Option<&MerakiChampion>, rates: Option<&OrderedMap<Rate>>) -> Result<Champion> {
    let key = en.key.parse().map_err(|_| Error::Data(format!("champion {}: key \"{}\" is not a number", en.id, en.key)))?;
    if en.spells.len() > SPELL_KEYS.len() {
        return Err(Error::Data(format!("champion {}: {} spells", en.id, en.spells.len())));
    }
    let (positions, position_rates) = positions(en, meraki, rates);
    let ranged = en.stats.get("attackrange").is_some_and(|range| *range > 300.0);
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
        attack_type: meraki.map_or_else(|| if ranged { "RANGED" } else { "MELEE" }.into(), |m| m.attack_type.clone()),
        damage_type: damage_type(en, meraki),
        ratings: ratings(en, meraki),
        passive_icon: format!("img/passive/{}", en.passive.image.full),
        spells: en.spells.iter().zip(SPELL_KEYS).map(|(s, key)| spell(s, key)).collect(),
        traits: text::champion_traits(en),
        scaling: text::champion_scaling(meraki),
        icon: format!("img/champion/{}.png", en.id),
    })
}
