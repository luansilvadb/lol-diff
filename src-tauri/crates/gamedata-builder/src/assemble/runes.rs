//! Rune trees and stat shards as the app's language-independent records.

use std::collections::HashMap;

use gamedata::{Rune, RuneData, RuneTree, Shard};

use crate::model::{ClientPerk, ClientStyle, PerkNames};
use crate::{js, Error, Result};

/// The rows of a tree's page that offer stat shards, not runes.
pub(super) const SHARD_ROW: &str = "kStatMod";

/// Where the database keeps the picture the client's path names.
pub(super) fn perk_icon(path: &str) -> Result<String> {
    let inside = path.split_once("/perk-images/").map(|(_, inside)| inside);
    let inside = inside.ok_or_else(|| Error::Data(format!("\"{path}\" is not the path of a rune picture")))?;
    Ok(format!("img/perk-images/{inside}"))
}

fn perk(perks: &HashMap<u32, ClientPerk>, id: u32) -> Result<&ClientPerk> {
    perks.get(&id).ok_or_else(|| Error::Data(format!("the client lists no rune {id}")))
}

fn name(names: &HashMap<u32, String>, id: u32) -> Result<String> {
    names.get(&id).cloned().ok_or_else(|| Error::Data(format!("the game names no rune or tree {id}")))
}

fn rune(id: u32, perks: &HashMap<u32, ClientPerk>, names: &PerkNames) -> Result<Rune> {
    let found = perk(perks, id)?;
    Ok(Rune { id, key: name(&names.runes, id)?, name_en: found.name.clone(), icon: perk_icon(&found.icon_path)? })
}

/// The trees in the order of their names, and every shard their rows offer, each once.
pub fn runes(styles: &[ClientStyle], perks: &HashMap<u32, ClientPerk>, names: &PerkNames) -> Result<RuneData> {
    let mut trees = Vec::new();
    let mut shards: Vec<u32> = Vec::new();
    for style in styles {
        let mut slots = Vec::new();
        for slot in &style.slots {
            if slot.kind == SHARD_ROW {
                let new: Vec<u32> = slot.perks.iter().copied().filter(|id| !shards.contains(id)).collect();
                shards.extend(new);
            } else {
                slots.push(slot.perks.iter().map(|&id| rune(id, perks, names)).collect::<Result<_>>()?);
            }
        }
        trees.push(RuneTree {
            id: style.id,
            key: name(&names.trees, style.id)?,
            name_en: style.name.clone(),
            icon: perk_icon(&style.icon_path)?,
            slots,
        });
    }
    trees.sort_by(|a, b| js::utf16_order(&a.key, &b.key));
    let shards = shards
        .into_iter()
        .map(|id| Ok(Shard { id, icon: perk_icon(&perk(perks, id)?.icon_path)? }))
        .collect::<Result<_>>()?;
    Ok(RuneData { trees, shards })
}
