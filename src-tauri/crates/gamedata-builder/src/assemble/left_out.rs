//! The descriptions the client's export left a value out of: items take what the game's tooltip
//! says instead, and no text goes out with a zero or a bare "%" the game does not write.

use std::collections::{BTreeMap, HashSet};

use gamedata::DbTexts;

use crate::model::ClientFiles;
use crate::text;

/// The items whose description lacks a value in some language: it is missing in every one, also
/// where the client writes nothing at all.
pub fn left_out<'a>(clients: impl Iterator<Item = &'a ClientFiles>) -> HashSet<u32> {
    let items = clients.flat_map(|files| files.items.values());
    items.filter(|item| text::lacks_value(&item.description)).map(|item| item.id).collect()
}

fn refuse(description: &mut String, game: &str, label: String, warnings: &mut Vec<String>) {
    if let Some(without) = text::refuse_missing(description, game) {
        *description = without;
        warnings.push(format!("{label}: a value the game's files do not give; its sentence is left out"));
    }
}

/// Corrects the texts of one language. `passives` are its item tooltips, `left_out` the items that
/// need them.
pub fn correct(
    texts: &mut DbTexts,
    lang: &str,
    passives: Option<&BTreeMap<u32, String>>,
    left_out: &HashSet<u32>,
    warnings: &mut Vec<String>,
) {
    for (id, item) in &mut texts.items {
        let game = passives.and_then(|passives| passives.get(id)).map(String::as_str);
        if let Some(game) = game.filter(|_| left_out.contains(id)) {
            item.description = text::from_game(&item.description, game);
        }
        refuse(&mut item.description, game.unwrap_or_default(), format!("{lang} item {id} ({})", item.name), warnings);
    }
    for (id, rune) in &mut texts.runes {
        if let Some(description) = &mut rune.description {
            refuse(description, "", format!("{lang} rune {id} ({})", rune.name), warnings);
        }
    }
    for (id, spell) in &mut texts.summoners {
        refuse(&mut spell.description, "", format!("{lang} summoner spell {id} ({})", spell.name), warnings);
    }
    for (id, champion) in &mut texts.champions {
        let passive = format!("{lang} champion {id} passive ({})", champion.passive.name);
        refuse(&mut champion.passive.description, "", passive, warnings);
        for spell in &mut champion.spells {
            let label = format!("{lang} champion {id} spell ({})", spell.name);
            refuse(&mut spell.description, "", label.clone(), warnings);
            refuse(&mut spell.cost_type, "", format!("{label} cost"), warnings);
        }
    }
}
