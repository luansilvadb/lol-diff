//! The source files and how they are loaded. Every one of them must arrive: a database built
//! without one would look complete and not be.

mod meraki;
mod riot;

use std::collections::HashMap;

use gamedata::{OrderedMap, DATA_LOCALES, FALLBACK_LOCALE};
use serde::de::DeserializeOwned;

pub use meraki::*;
pub use riot::*;

use crate::source::{Source, DDRAGON, MERAKI};
use crate::{Error, Result};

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
}

fn json<T: DeserializeOwned>(source: &dyn Source, url: &str) -> Result<T> {
    let bytes = source.get(url)?;
    // `fetch().json()` skips a byte order mark; serde_json does not.
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    serde_json::from_slice(text).map_err(|e| Error::Shape { url: url.to_string(), reason: e.to_string() })
}

fn locale(source: &dyn Source, version: &str, loc: &str) -> Result<Locale> {
    let base = format!("{DDRAGON}/cdn/{version}/data/{loc}");
    Ok(Locale {
        champions: json::<DataFile<DdChampion>>(source, &format!("{base}/championFull.json"))?.data,
        items: json::<DataFile<DdItem>>(source, &format!("{base}/item.json"))?.data,
        runes: json(source, &format!("{base}/runesReforged.json"))?,
        summoners: json::<DataFile<DdSummoner>>(source, &format!("{base}/summoner.json"))?.data,
    })
}

pub fn latest_version(source: &dyn Source) -> Result<String> {
    let url = format!("{DDRAGON}/api/versions.json");
    let versions: Vec<String> = json(source, &url)?;
    versions.into_iter().next().ok_or(Error::Shape { url, reason: "no versions listed".into() })
}

pub fn load(source: &dyn Source, version: String) -> Result<Inputs> {
    let en = locale(source, &version, FALLBACK_LOCALE)?;
    let translations = DATA_LOCALES
        .iter()
        .map(|&(lang, loc)| Ok((lang, (loc != FALLBACK_LOCALE).then(|| locale(source, &version, loc)).transpose()?)))
        .collect::<Result<_>>()?;
    Ok(Inputs {
        en,
        translations,
        champions: json(source, &format!("{MERAKI}/champions.json"))?,
        // Play rate per position (% of games), keyed by champion key.
        rates: json(source, &format!("{MERAKI}/championrates.json"))?,
        items: json(source, &format!("{MERAKI}/items.json"))?,
        version,
    })
}
