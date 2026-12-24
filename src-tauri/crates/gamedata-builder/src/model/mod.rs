//! The source files and how they are loaded. Every one of them must arrive: a database built
//! without one would look complete and not be.

mod cdragon;
mod game;
mod game_items;
mod lenient;
mod meraki;
mod riot;
mod statistics;

use std::collections::HashMap;

use gamedata::{OrderedMap, DATA_LOCALES, FALLBACK_LOCALE};
use serde::de::DeserializeOwned;

pub use cdragon::{
    champion_listing_url, items_url, strings_url, AttackType, GameChampion, GameDamage, PlaystyleInfo, TacticalInfo,
};
pub use game_items::{DataValue, GameItem, GameItems, ItemClient, ItemFile, StringTable};
pub use meraki::*;
pub use riot::*;

use crate::source::{Source, DDRAGON, FORK};
use crate::{Error, Result};

const LOCALE_FILES: [&str; 4] = ["championFull.json", "item.json", "runesReforged.json", "summoner.json"];

/// One locale's champion, item, rune and summoner spell files.
pub struct Locale {
    pub champions: OrderedMap<DdChampion>,
    pub items: OrderedMap<DdItem>,
    pub runes: Vec<DdRuneTree>,
    pub summoners: OrderedMap<DdSummoner>,
}

pub struct Inputs {
    pub version: String,
    /// The fallback locale (en_US).
    pub en: Locale,
    /// Each app language with its locale; None when that is the fallback one.
    pub translations: Vec<(&'static str, Option<Locale>)>,
    /// Per champion id, from the Meraki fork.
    pub champions: HashMap<String, MerakiChampion>,
    /// Per champion id, from the game's files.
    pub game: HashMap<String, GameChampion>,
    /// Per champion key, the pick rate of each position in percent.
    pub rates: HashMap<String, OrderedMap<f64>>,
    pub items: GameItems,
    /// Champions a source does not list and entries left out because they could not be read.
    pub warnings: Vec<String>,
}

fn parse<T: DeserializeOwned>(bytes: &[u8]) -> serde_json::Result<T> {
    // `fetch().json()` skips a byte order mark; serde_json does not.
    serde_json::from_slice(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes))
}

fn json<T: DeserializeOwned>(source: &dyn Source, url: &str) -> Result<T> {
    let bytes = source.get(url)?;
    parse(&bytes).map_err(|e| Error::Shape { url: url.to_string(), reason: e.to_string() })
}

fn locale(source: &dyn Source, version: &str, loc: &str) -> Result<Locale> {
    let base = format!("{DDRAGON}/cdn/{version}/data/{loc}");
    let [champions, items, runes, summoners] = LOCALE_FILES.map(|file| format!("{base}/{file}"));
    Ok(Locale {
        champions: json::<DataFile<DdChampion>>(source, &champions)?.data,
        items: json::<DataFile<DdItem>>(source, &items)?.data,
        runes: json(source, &runes)?,
        summoners: json::<DataFile<DdSummoner>>(source, &summoners)?.data,
    })
}

pub fn versions_url() -> String {
    format!("{DDRAGON}/api/versions.json")
}

fn fork_champions_url() -> String {
    format!("{FORK}/champions.json")
}

/// Every source file `load` reads for a version but the game's champion files, which
/// `champion_listing_url` stands for, so a caller can ask whether any has changed.
pub fn source_urls(version: &str) -> Result<Vec<String>> {
    let mut urls = Vec::new();
    let others = DATA_LOCALES.iter().map(|&(_, loc)| loc).filter(|&loc| loc != FALLBACK_LOCALE);
    for loc in std::iter::once(FALLBACK_LOCALE).chain(others) {
        urls.extend(LOCALE_FILES.map(|file| format!("{DDRAGON}/cdn/{version}/data/{loc}/{file}")));
    }
    urls.extend([fork_champions_url(), cdragon::statistics_url(version)?, items_url(version)?]);
    for (_, loc) in DATA_LOCALES {
        urls.push(strings_url(version, loc)?);
    }
    Ok(urls)
}

pub fn latest_version(source: &dyn Source) -> Result<String> {
    let url = versions_url();
    let versions: Vec<String> = json(source, &url)?;
    versions.into_iter().next().ok_or(Error::Shape { url, reason: "no versions listed".into() })
}

fn game_items(source: &dyn Source, version: &str) -> Result<GameItems> {
    let url = items_url(version)?;
    let file = json(source, &url)?;
    let strings = DATA_LOCALES
        .iter()
        .map(|&(lang, loc)| Ok((lang, json(source, &strings_url(version, loc)?)?)))
        .collect::<Result<_>>()?;
    Ok(GameItems { url, file, strings })
}

pub fn load(source: &dyn Source, version: String) -> Result<Inputs> {
    let en = locale(source, &version, FALLBACK_LOCALE)?;
    let translations = DATA_LOCALES
        .iter()
        .map(|&(lang, loc)| Ok((lang, (loc != FALLBACK_LOCALE).then(|| locale(source, &version, loc)).transpose()?)))
        .collect::<Result<_>>()?;
    let mut warnings = Vec::new();
    let url = fork_champions_url();
    let entries: lenient::Entries = json(source, &url)?;
    for id in en.champions.keys().filter(|id| !entries.contains_key(*id)) {
        warnings.push(format!("Meraki fork champions.json does not list champion {id}"));
    }
    let champions = lenient::readable("Meraki fork champions.json", &url, entries, &mut warnings)?;
    let listed = game::listed(source, &version, &en.champions, &mut warnings)?;
    let rates = game::rates(source, &version, &en.champions, &mut warnings)?;
    let items = game_items(source, &version)?;
    // Last, as they are many: whatever else fails is found before.
    let game = game::champions(source, &version, &listed, &mut warnings)?;
    Ok(Inputs { en, translations, champions, game, rates, items, warnings, version })
}
