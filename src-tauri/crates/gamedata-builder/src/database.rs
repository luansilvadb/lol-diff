//! Building the database into a folder: champions.json / items.json / runes.json /
//! summoners.json hold language-independent data, texts/<lang>.json the translated names and
//! descriptions, img/ the icons, and meta.json, written last, says the rest is complete.
//!
//! Every source is read and analysed before the first file is written, so a source that fails
//! leaves the folder as it was.

use std::path::Path;
use std::time::SystemTime;

use gamedata::{Champion, DbMeta, DATA_LOCALES, SCHEMA};

use crate::assemble::{self, Download};
use crate::model::{self, Inputs};
use crate::output::{download_icons, write_file};
use crate::source::Source;
use crate::{js, time, Result};

pub struct Options<'a> {
    pub out: &'a Path,
    pub icons: bool,
}

pub struct Report {
    pub meta: DbMeta,
    /// What the database refers to, whether or not it was downloaded.
    pub icon_files: Vec<Download>,
    pub failures: Vec<String>,
    /// Champions a source does not list and entries left out because they could not be read.
    pub warnings: Vec<String>,
    /// Every item id Data Dragon's item.json lists, also those not in the shop: `from` and
    /// `into` may name them.
    pub declared_items: Vec<u32>,
}

fn champions(inputs: &Inputs) -> Result<Vec<Champion>> {
    let mut all: Vec<_> = inputs.en.champions.iter().collect();
    all.sort_by(|(a, _), (b, _)| js::utf16_order(a, b));
    all.into_iter()
        .map(|(id, en)| assemble::champion(en, inputs.champions.get(id), inputs.game.get(id), inputs.rates.get(&en.key)))
        .collect()
}

pub fn build_database(source: &dyn Source, options: &Options, progress: &(dyn Fn(&str) + Sync)) -> Result<Report> {
    let write = |name: &str, text: String| write_file(&options.out.join(name), text.as_bytes());
    progress("checking the newest version");
    let version = model::latest_version(source)?;
    progress(&format!("patch {version}: reading the sources"));
    let inputs = model::load(source, version)?;
    let declared_items = inputs.en.items.keys().filter_map(|id| id.parse().ok()).collect();
    let mut warnings = inputs.warnings.clone();

    progress("analyzing");
    let champions = champions(&inputs)?;
    let assemble::Shop { items, effects } = assemble::items(&inputs.en.items, &inputs.items, &mut warnings)?;
    let runes = assemble::runes(&inputs.en.runes);
    let summoners = assemble::summoners(&inputs.en.summoners)?;
    let ids: Vec<&String> = champions.iter().map(|champion| &champion.id).collect();
    let texts = inputs
        .translations
        .iter()
        .map(|(lang, locale)| {
            let locale = locale.as_ref().unwrap_or(&inputs.en);
            let texts = assemble::texts_of(locale, &inputs.en, &ids, &items, effects.get(lang))?;
            Ok((*lang, js::stringify(&texts)?))
        })
        .collect::<Result<Vec<_>>>()?;
    for (lang, text) in texts {
        write(&format!("texts/{lang}.json"), text)?;
    }

    let icon_files = assemble::icon_downloads(&inputs.version, &champions, &items, &runes, &summoners);
    let failures = if options.icons {
        download_icons(source, options.out, &icon_files, &|done, total| {
            if done % 100 == 0 || done == total {
                progress(&format!("icons {done}/{total}"));
            }
        })
    } else {
        Vec::new()
    };

    write("champions.json", js::stringify(&champions)?)?;
    write("items.json", js::stringify(&items)?)?;
    write("runes.json", js::stringify(&runes)?)?;
    write("summoners.json", js::stringify(&summoners)?)?;
    let meta = DbMeta {
        schema: Some(SCHEMA),
        version: inputs.version,
        languages: Some(DATA_LOCALES.iter().map(|(lang, _)| lang.to_string()).collect()),
        built_at: time::iso_millis(SystemTime::now()),
        champions: champions.len(),
        items: items.len(),
        failures: Some(failures.len()),
    };
    // Whole numbers and texts only, so the two-space layout of serde_json is JavaScript's.
    write("meta.json", serde_json::to_string_pretty(&meta)?)?;
    Ok(Report { meta, icon_files, failures, warnings, declared_items })
}
