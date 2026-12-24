//! Every icon the database refers to, with the Data Dragon URL it comes from.

use gamedata::{Champion, Item, RuneData, SummonerSpell};
use serde::Serialize;

use crate::source::DDRAGON;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Download {
    pub url: String,
    /// Where it goes, relative to the database folder.
    pub rel: String,
}

fn from(base: &str, rel: &str) -> Download {
    Download { url: format!("{base}/{rel}"), rel: rel.to_string() }
}

pub fn icon_downloads(
    version: &str,
    champions: &[Champion],
    items: &[Item],
    runes: &RuneData,
    summoners: &[SummonerSpell],
) -> Vec<Download> {
    let cdn = format!("{DDRAGON}/cdn/{version}");
    // Rune and shard icons are not versioned: they live under /cdn/img/perk-images/...
    let unversioned = format!("{DDRAGON}/cdn");
    let mut files = Vec::new();
    for tree in &runes.trees {
        files.push(from(&unversioned, &tree.icon));
        files.extend(tree.slots.iter().flatten().map(|rune| from(&unversioned, &rune.icon)));
    }
    files.extend(runes.shards.iter().map(|shard| from(&unversioned, &shard.icon)));
    files.extend(summoners.iter().map(|spell| {
        let name = spell.icon.rsplit('/').next().unwrap_or_default();
        Download { url: format!("{cdn}/img/spell/{name}"), rel: spell.icon.clone() }
    }));
    for champion in champions {
        files.push(from(&cdn, &champion.icon));
        files.push(from(&cdn, &champion.passive_icon));
        files.extend(champion.spells.iter().map(|spell| from(&cdn, &spell.icon)));
    }
    files.extend(items.iter().map(|item| from(&cdn, &item.icon)));
    files
}
