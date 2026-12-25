//! Every icon the database refers to, with the address it comes from.

use gamedata::{Champion, Item, RuneData, SummonerSpell, FALLBACK_LOCALE};
use serde::Serialize;

use crate::model::{client_asset, client_file, game_texture, Champions, ClientFiles};
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Download {
    pub url: String,
    /// Where it goes, relative to the database folder.
    pub rel: String,
}

/// The records that name icons.
pub struct Records<'a> {
    pub champions: &'a [Champion],
    pub items: &'a [Item],
    pub runes: &'a RuneData,
    pub summoners: &'a [SummonerSpell],
}

fn found<T>(source: Option<T>, what: &str, id: &dyn std::fmt::Display) -> Result<T> {
    source.ok_or_else(|| Error::Data(format!("no source for the icon of {what} {id}")))
}

fn download(url: String, rel: &str) -> Download {
    Download { url, rel: rel.to_string() }
}

// Trees and runes are pictured by the client's path of each; shards are perks as the runes are.
fn rune_icons(patch: &str, files: &ClientFiles, runes: &RuneData, out: &mut Vec<Download>) -> Result<()> {
    let style = |id: u32| found(files.styles.iter().find(|style| style.id == id), "rune tree", &id);
    let perk = |id: u32| found(files.perks.get(&id), "rune", &id);
    for tree in &runes.trees {
        out.push(download(client_asset(patch, &style(tree.id)?.icon_path), &tree.icon));
        for rune in tree.slots.iter().flatten() {
            out.push(download(client_asset(patch, &perk(rune.id)?.icon_path), &rune.icon));
        }
    }
    for shard in &runes.shards {
        out.push(download(client_asset(patch, &perk(shard.id)?.icon_path), &shard.icon));
    }
    Ok(())
}

fn champion_icons(patch: &str, sources: &Champions, champions: &[Champion], out: &mut Vec<Download>) -> Result<()> {
    for champion in champions {
        let id = &champion.id;
        let source = found(sources.all.iter().find(|source| source.id == *id), "champion", id)?;
        let client = found(sources.english.get(id), "champion", id)?;
        let portrait = format!("champion-icons/{}.png", source.key);
        out.push(download(client_file(patch, FALLBACK_LOCALE, &portrait), &champion.icon));
        out.push(download(game_texture(patch, &source.record.passive_icon), &champion.passive_icon));
        for (spell, found) in champion.spells.iter().zip(&client.spells) {
            out.push(download(client_asset(patch, &found.ability_icon_path), &spell.icon));
        }
    }
    Ok(())
}

pub fn icon_downloads(
    patch: &str,
    sources: &Champions,
    files: &ClientFiles,
    records: &Records,
) -> Result<Vec<Download>> {
    let mut out = Vec::new();
    rune_icons(patch, files, records.runes, &mut out)?;
    for spell in records.summoners {
        let found = found(files.summoners.iter().find(|s| s.id == spell.id), "summoner spell", &spell.id)?;
        out.push(download(client_asset(patch, &found.icon_path), &spell.icon));
    }
    champion_icons(patch, sources, records.champions, &mut out)?;
    for item in records.items {
        let found = found(files.items.get(&item.id), "item", &item.id)?;
        out.push(download(client_asset(patch, &found.icon_path), &item.icon));
    }
    Ok(out)
}
