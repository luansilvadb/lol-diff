//! Rune trees and summoner spells as the app's language-independent records.

use gamedata::{OrderedMap, Rune, RuneData, RuneTree, Shard, SummonerSpell};

use crate::model::{DdRune, DdRuneTree, DdSummoner};
use crate::{js, Error, Result};

/// The stat shards, which Data Dragon does not list.
const SHARDS: [(u32, &str); 7] = [
    (5008, "StatModsAdaptiveForceIcon"),
    (5005, "StatModsAttackSpeedIcon"),
    (5007, "StatModsCDRScalingIcon"),
    (5010, "StatModsMovementSpeedIcon"),
    (5001, "StatModsHealthScalingIcon"),
    (5011, "StatModsHealthPlusIcon"),
    (5013, "StatModsTenacityIcon"),
];

fn rune(rune: &DdRune) -> Rune {
    Rune { id: rune.id, key: rune.key.clone(), name_en: rune.name.clone(), icon: format!("img/{}", rune.icon) }
}

pub fn runes(trees: &[DdRuneTree]) -> RuneData {
    RuneData {
        trees: trees
            .iter()
            .map(|tree| RuneTree {
                id: tree.id,
                key: tree.key.clone(),
                name_en: tree.name.clone(),
                icon: format!("img/{}", tree.icon),
                slots: tree.slots.iter().map(|slot| slot.runes.iter().map(rune).collect()).collect(),
            })
            .collect(),
        shards: SHARDS.iter().map(|&(id, icon)| Shard { id, icon: format!("img/perk-images/StatMods/{icon}.png") }).collect(),
    }
}

/// The spells of Summoner's Rift.
pub fn summoners(en: &OrderedMap<DdSummoner>) -> Result<Vec<SummonerSpell>> {
    js::entries(en)
        .into_iter()
        .filter(|(_, spell)| spell.modes.iter().any(|mode| mode == "CLASSIC"))
        .map(|(_, spell)| {
            let number = |_| Error::Data(format!("summoner spell {}: key \"{}\" is not a number", spell.id, spell.key));
            Ok(SummonerSpell {
                id: spell.key.parse().map_err(number)?,
                key: spell.id.clone(),
                name_en: spell.name.clone(),
                cooldown: spell.cooldown_burn.clone(),
                icon: format!("img/summoner/{}", spell.image.full),
            })
        })
        .collect()
}
