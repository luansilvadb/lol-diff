//! Building the database into a folder: champions.json / items.json / runes.json /
//! summoners.json hold language-independent data, lanes.json what each champion starts from in each
//! lane, matchups.json who does well against whom; texts/<lang>.json the translated names and
//! descriptions, img/ the icons, and meta.json, written last, says the rest is complete.
//!
//! Every source is read and analysed before the first file is written, so a source that fails
//! leaves the folder as it was.

use std::path::Path;
use std::time::SystemTime;

use gamedata::{Champion, DbMeta, DbTexts, Item, DATA_LOCALES, FALLBACK_LOCALE, LANES_FILE, MATCHUPS_FILE, SCHEMA};

use crate::assemble::{self, ChampionSources, Download, Language, Records, Shop};
use crate::lanes::{self, Kept};
use crate::model::{self, Inputs, StringTable};
use crate::output::{download_icons, write_file};
use crate::source::{Source, Stamped};
use crate::{js, time, Error, Result};

/// Counted from saved matches: who faces whom grows old slowly, and no patch asks for it again.
const MATCHUPS: &str = include_str!("../data/matchups.json");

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
    /// What entered lanes.json by itself, for somebody to look at.
    pub news: Vec<String>,
}

// The strings of an app language.
fn table<'a>(inputs: &'a Inputs, language: &str) -> Result<&'a StringTable> {
    let found = inputs.items.strings.iter().find(|(lang, _)| *lang == language).map(|(_, table)| table);
    found.ok_or_else(|| Error::Data(format!("no strings for the language {language}")))
}

fn english_table(inputs: &Inputs) -> Result<&StringTable> {
    let english = DATA_LOCALES.iter().find(|(_, locale)| *locale == FALLBACK_LOCALE);
    table(inputs, english.map_or("", |(lang, _)| lang))
}

fn champions(inputs: &Inputs, kept: &Kept, warnings: &mut Vec<String>) -> Result<Vec<Champion>> {
    let strings = english_table(inputs)?;
    let one = |champion: &model::SourceChampion| {
        let english = inputs.champions.english.get(&champion.id);
        let english = english.ok_or_else(|| Error::Data(format!("no file for champion {}", champion.id)))?;
        let kept = kept.champions.get(&champion.id);
        let rates = inputs.rates.get(&champion.key.to_string());
        assemble::champion(&ChampionSources { champion, english, kept, rates, strings }, warnings)
    };
    inputs.champions.all.iter().map(one).collect()
}

// The texts of every app language, written as they go to the files.
fn texts(
    inputs: &Inputs,
    items: &[Item],
    shop: &assemble::ShopEffects,
    passives: &assemble::ShopPassives,
    warnings: &mut Vec<String>,
) -> Result<Vec<(&'static str, String)>> {
    let translated = inputs.translations.iter().filter_map(|(_, files)| files.as_ref());
    let left_out = assemble::left_out(std::iter::once(&inputs.english).chain(translated));
    let strings = english_table(inputs)?;
    let english = Language { lang: "en", files: &inputs.english, champions: &inputs.champions.english, strings };
    let mut all = Vec::new();
    for ((lang, files), (_, champions)) in inputs.translations.iter().zip(&inputs.champions.translations) {
        let language = Language {
            lang,
            files: files.as_ref().unwrap_or(english.files),
            champions: champions.as_ref().unwrap_or(english.champions),
            strings: table(inputs, lang)?,
        };
        let mut texts: DbTexts =
            assemble::texts_of(&language, &english, &inputs.champions.all, items, shop.get(lang))?;
        assemble::correct(&mut texts, lang, passives.get(lang), &left_out, warnings);
        all.push((*lang, js::stringify(&texts)?));
    }
    Ok(all)
}

pub fn build_database(source: &dyn Source, options: &Options, progress: &(dyn Fn(&str) + Sync)) -> Result<Report> {
    let write = |name: &str, text: String| write_file(&options.out.join(name), text.as_bytes());
    progress("checking the newest version");
    let patch = model::current_patch(source)?;
    progress(&format!("patch {}: reading the sources", patch.version));
    let source = Stamped::new(source, &patch.number, &patch.stamp);
    let inputs = model::load(&source, &patch.number)?;
    let mut warnings = inputs.warnings.clone();

    progress("analyzing");
    let kept = Kept::read()?;
    let champions = champions(&inputs, &kept, &mut warnings)?;
    let Shop { items, effects, passives } =
        assemble::items(&inputs.english.items, &inputs.rift.items, &inputs.items, &mut warnings)?;
    let runes = assemble::runes(&inputs.english.styles, &inputs.english.perks, &inputs.perks)?;
    let summoners = assemble::summoners(&inputs.english.summoners, &inputs.rift.spells, english_table(&inputs)?)?;
    let records = Records { champions: &champions, items: &items, runes: &runes, summoners: &summoners };
    let made = lanes::made(&kept, &records);
    let texts = texts(&inputs, &items, &effects, &passives, &mut warnings)?;
    for (lang, text) in texts {
        write(&format!("texts/{lang}.json"), text)?;
    }

    let icon_files = assemble::icon_downloads(&patch.number, &inputs.champions, &inputs.english, &records)?;
    let failures = if options.icons {
        download_icons(&source, options.out, &icon_files, &|done, total| {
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
    write(LANES_FILE, js::stringify(&made.lanes)?)?;
    write(MATCHUPS_FILE, MATCHUPS.to_string())?;
    let meta = DbMeta {
        schema: Some(SCHEMA),
        version: patch.version,
        languages: Some(DATA_LOCALES.iter().map(|(lang, _)| lang.to_string()).collect()),
        built_at: time::iso_millis(SystemTime::now()),
        champions: champions.len(),
        items: items.len(),
        failures: Some(failures.len()),
    };
    // Whole numbers and texts only, so the two-space layout of serde_json is JavaScript's.
    write("meta.json", serde_json::to_string_pretty(&meta)?)?;
    Ok(Report { meta, icon_files, failures, warnings, news: made.news })
}
