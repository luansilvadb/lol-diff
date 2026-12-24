//! The source files and how they are loaded. Every one of them must arrive: a database built
//! without one would look complete and not be.

mod lenient;
mod meraki;
mod riot;

use std::collections::HashMap;

use gamedata::{OrderedMap, DATA_LOCALES, FALLBACK_LOCALE};
use serde::de::DeserializeOwned;

pub use meraki::*;
pub use riot::*;

use crate::source::{Source, DDRAGON, MERAKI};
use crate::{Error, Result};

const LOCALE_FILES: [&str; 4] = ["championFull.json", "item.json", "runesReforged.json", "summoner.json"];
const MERAKI_FILES: [&str; 3] = ["champions.json", "championrates.json", "items.json"];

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
    pub champions: HashMap<String, MerakiChampion>,
    pub rates: RatesFile,
    pub items: HashMap<String, MerakiItem>,
    /// Meraki entries left out because they could not be read.
    pub warnings: Vec<String>,
}

fn json<T: DeserializeOwned>(source: &dyn Source, url: &str) -> Result<T> {
    let bytes = source.get(url)?;
    // `fetch().json()` skips a byte order mark; serde_json does not.
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    serde_json::from_slice(text).map_err(|e| Error::Shape { url: url.to_string(), reason: e.to_string() })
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

/// Every source file `load` reads for a version, so a caller can ask whether any has changed.
pub fn source_urls(version: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let others = DATA_LOCALES.iter().map(|&(_, loc)| loc).filter(|&loc| loc != FALLBACK_LOCALE);
    for loc in std::iter::once(FALLBACK_LOCALE).chain(others) {
        urls.extend(LOCALE_FILES.map(|file| format!("{DDRAGON}/cdn/{version}/data/{loc}/{file}")));
    }
    urls.extend(MERAKI_FILES.map(|file| format!("{MERAKI}/{file}")));
    urls
}

pub fn latest_version(source: &dyn Source) -> Result<String> {
    let url = versions_url();
    let versions: Vec<String> = json(source, &url)?;
    versions.into_iter().next().ok_or(Error::Shape { url, reason: "no versions listed".into() })
}

pub fn load(source: &dyn Source, version: String) -> Result<Inputs> {
    let en = locale(source, &version, FALLBACK_LOCALE)?;
    let translations = DATA_LOCALES
        .iter()
        .map(|&(lang, loc)| Ok((lang, (loc != FALLBACK_LOCALE).then(|| locale(source, &version, loc)).transpose()?)))
        .collect::<Result<_>>()?;
    let [champions, rates, items] = MERAKI_FILES.map(|file| format!("{MERAKI}/{file}"));
    let mut warnings = Vec::new();
    let champions = lenient::readable(MERAKI_FILES[0], &champions, json(source, &champions)?, &mut warnings)?;
    // Play rate per position (% of games), keyed by champion key.
    let entries: lenient::RatesEntries = json(source, &rates)?;
    let rates = RatesFile { data: lenient::readable(MERAKI_FILES[1], &rates, entries.data, &mut warnings)? };
    let items = lenient::readable(MERAKI_FILES[2], &items, json(source, &items)?, &mut warnings)?;
    Ok(Inputs { en, translations, champions, rates, items, warnings, version })
}
