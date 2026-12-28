//! The source files and how they are loaded. Every one of them must arrive: a database built
//! without one would look complete and not be.

mod champion;
mod champions;
mod client;
mod game_items;
mod lenient;
mod meraki;
mod patch;
mod perks;
mod record;
mod rift;
mod roster;
mod statistics;
mod stats;
mod urls;

use std::collections::HashMap;

use gamedata::{OrderedMap, DATA_LOCALES, FALLBACK_LOCALE};
use serde::de::{DeserializeOwned, IgnoredAny};

pub use champion::*;
pub use champions::{ChampionFiles, Champions, SourceChampion};
pub use client::{ClientFiles, ClientItem, ClientPerk, ClientStyle, ClientSummoner, StyleSlot};
pub use game_items::{DataValue, GameItem, GameItems, ItemClient, ItemFile, StringTable};
pub use meraki::*;
pub use patch::{current_patch, latest_url, Patch};
pub use perks::{perk_names, PerkNames};
pub use record::{champion_record, ChampionRecord, LevelRow, SpellNumbers, SpellRecord, SpellValue};
pub use rift::{rift, Rift};
pub use urls::*;

use crate::source::Source;
use crate::{Error, Result};

/// Files of the game kept as they came, for the combat sheets.
pub struct GameFiles {
    pub items: Vec<u8>,
    pub perks: Vec<u8>,
    pub shared: Vec<u8>,
}

pub struct Inputs {
    pub champions: Champions,
    /// The client's other files in English, which also fill in what a language lacks.
    pub english: ClientFiles,
    /// Per app language, its client files; None for the one that is English.
    pub translations: Vec<(&'static str, Option<ClientFiles>)>,
    /// Per champion id, from the Meraki fork.
    pub meraki: HashMap<String, MerakiChampion>,
    /// Per champion key, the pick rate of each position in percent.
    pub rates: HashMap<String, OrderedMap<f64>>,
    pub items: GameItems,
    pub rift: Rift,
    pub perks: PerkNames,
    pub files: GameFiles,
    /// Champions a source does not list and entries left out because they could not be read.
    pub warnings: Vec<String>,
}

pub(crate) fn parse<T: DeserializeOwned>(bytes: &[u8]) -> serde_json::Result<T> {
    // `fetch().json()` skips a byte order mark; serde_json does not.
    serde_json::from_slice(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes))
}

fn json<T: DeserializeOwned>(source: &dyn Source, url: &str) -> Result<T> {
    let bytes = source.get(url)?;
    parse(&bytes).map_err(|e| Error::Shape { url: url.to_string(), reason: e.to_string() })
}

// A file read by a reader of its own. Its bytes come back too: what the combat sheets read again
// is not fetched twice.
fn file<T>(source: &dyn Source, url: &str, read: fn(&[u8]) -> serde_json::Result<T>) -> Result<(T, Vec<u8>)> {
    let bytes = source.get(url)?;
    let found = read(&bytes).map_err(|e| Error::Shape { url: url.to_string(), reason: e.to_string() })?;
    Ok((found, bytes))
}

// The item records with their strings in each language, and the records' bytes.
fn game_items(source: &dyn Source, patch: &str) -> Result<(GameItems, Vec<u8>)> {
    let url = item_records(patch);
    let (records, bytes) = file(source, &url, parse)?;
    let table = |&(lang, locale): &(&'static str, &str)| Ok((lang, json(source, &strings(patch, locale))?));
    let strings = DATA_LOCALES.iter().map(table).collect::<Result<_>>()?;
    Ok((GameItems { url, file: records, strings }, bytes))
}

fn meraki_champions(
    source: &dyn Source,
    champions: &Champions,
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, MerakiChampion>> {
    let url = fork_champions();
    let entries: lenient::Entries = json(source, &url)?;
    for champion in champions.all.iter().filter(|champion| !entries.contains_key(&champion.id)) {
        warnings.push(format!("Meraki fork champions.json does not list champion {}", champion.id));
    }
    lenient::readable("Meraki fork champions.json", &url, entries, warnings)
}

fn rates(
    source: &dyn Source,
    patch: &str,
    champions: &Champions,
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, OrderedMap<f64>>> {
    let url = statistics(patch);
    let script = source.get(&url)?;
    let rates =
        statistics::position_rates(&String::from_utf8_lossy(&script)).map_err(|reason| Error::Shape { url, reason })?;
    for champion in champions.all.iter().filter(|champion| !rates.contains_key(&champion.key.to_string())) {
        let (id, key) = (&champion.id, champion.key);
        warnings.push(format!("CommunityDragon champion statistics list no position for {id} ({key})"));
    }
    Ok(rates)
}

pub fn load(source: &dyn Source, patch: &str) -> Result<Inputs> {
    let mut warnings = Vec::new();
    let english = client::load(source, patch, FALLBACK_LOCALE, &mut warnings)?;
    let translations = DATA_LOCALES
        .iter()
        .map(|&(lang, locale)| {
            let files = (locale != FALLBACK_LOCALE).then(|| client::load(source, patch, locale, &mut warnings));
            Ok((lang, files.transpose()?))
        })
        .collect::<Result<_>>()?;
    let (items, item_bytes) = game_items(source, patch)?;
    let (rift, _) = file(source, &rift_records(patch), rift::rift)?;
    let (perks, perk_bytes) = file(source, &perk_records(patch), perks::perk_names)?;
    // Only the sheets read it: checked here, where a fault still names the file.
    let (_, shared_bytes) = file(source, &shared_records(patch), parse::<IgnoredAny>)?;
    let files = GameFiles { items: item_bytes, perks: perk_bytes, shared: shared_bytes };
    // Last, as they are many: whatever else fails is found before.
    let champions = champions::load(source, patch, &mut warnings)?;
    let meraki = meraki_champions(source, &champions, &mut warnings)?;
    let rates = rates(source, patch, &champions, &mut warnings)?;
    Ok(Inputs { champions, english, translations, meraki, rates, items, rift, perks, files, warnings })
}
