//! Building the database into a folder: champions.json / items.json / runes.json /
//! summoners.json hold language-independent data, kits.json and gear.json the combat sheets,
//! typical.json what each champion usually buys, strength.json how much it wins in real matches,
//! tested.json what real players have tried with it, force.json how strong the engine finds each
//! build, and progress.json (once measured) how far it has come; texts/<lang>.json the translated
//! names and descriptions, img/ the icons, and meta.json, written last, says the rest is complete.
//!
//! Every source is read and analysed, and the usual builds worked out, before the first file is
//! written, so a source that fails leaves the folder as it was.

use std::path::Path;
use std::time::SystemTime;

use coach::{draft, force, tested};
use gamedata::{
    Champion, DbMeta, DbTexts, Item, DATA_LOCALES, FALLBACK_LOCALE, FORCE_FILE, GEAR_FILE, KITS_FILE, PROGRESS_FILE,
    SCHEMA, STRENGTH_FILE, TESTED_FILE, TYPICAL_FILE,
};

use crate::assemble::{self, ChampionSources, Download, Language, Records, Shop};
use crate::model::{self, Inputs, StringTable};
use crate::output::{download_icons, write_file};
use crate::review::{evidence, Draft};
use crate::sheets::sheets;
use crate::source::{Source, Stamped};
use crate::typical::Sources;
use crate::{js, kept, time, Error, Result};

pub struct Options<'a> {
    pub out: &'a Path,
    pub icons: bool,
    /// Gives typical.json for these files (`typical::make`): it takes minutes, and whoever has the
    /// table of the same files already gives that one.
    pub typical: &'a dyn Fn(&Sources) -> Result<Vec<u8>>,
}

pub struct Report {
    pub meta: DbMeta,
    /// What the database refers to, whether or not it was downloaded.
    pub icon_files: Vec<Download>,
    pub failures: Vec<String>,
    /// Champions a source does not list and entries left out because they could not be read.
    pub warnings: Vec<String>,
    /// Every item id the client lists, also those not in the shop: `from` and `into` may name
    /// them.
    pub declared_items: Vec<u32>,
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

fn champions(inputs: &Inputs, warnings: &mut Vec<String>) -> Result<Vec<Champion>> {
    let strings = english_table(inputs)?;
    let one = |champion: &model::SourceChampion| {
        let english = inputs.champions.english.get(&champion.id);
        let english = english.ok_or_else(|| Error::Data(format!("no file for champion {}", champion.id)))?;
        let meraki = inputs.meraki.get(&champion.id);
        let rates = inputs.rates.get(&champion.key.to_string());
        assemble::champion(&ChampionSources { champion, english, meraki, rates, strings }, warnings)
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
    build_database_reviewed(source, options, progress, &|_| {})
}

/// The same, showing the files to `review` before anything is worked out from them.
pub fn build_database_reviewed(
    source: &dyn Source,
    options: &Options,
    progress: &(dyn Fn(&str) + Sync),
    review: &dyn Fn(Draft),
) -> Result<Report> {
    let write = |name: &str, text: String| write_file(&options.out.join(name), text.as_bytes());
    progress("checking the newest version");
    let patch = model::current_patch(source)?;
    progress(&format!("patch {}: reading the sources", patch.version));
    let source = Stamped::new(source, &patch.number, &patch.stamp);
    let inputs = model::load(&source, &patch.number)?;
    let mut declared_items: Vec<u32> = inputs.english.items.keys().copied().collect();
    declared_items.sort_unstable();
    let mut warnings = inputs.warnings.clone();

    progress("analyzing");
    let champions = champions(&inputs, &mut warnings)?;
    let Shop { items, effects, passives } =
        assemble::items(&inputs.english.items, &inputs.rift.items, &inputs.items, &mut warnings)?;
    let runes = assemble::runes(&inputs.english.styles, &inputs.english.perks, &inputs.perks)?;
    let summoners = assemble::summoners(&inputs.english.summoners, &inputs.rift.spells, english_table(&inputs)?)?;
    let records = Records { champions: &champions, items: &items, runes: &runes, summoners: &summoners };
    progress("reading the combat sheets");
    let mut sheets = sheets(&inputs, &records, english_table(&inputs)?, &patch.number, &mut warnings)?;
    let mut champions_file = js::stringify(&champions)?;
    let (mut items_file, mut runes_file) = (js::stringify(&items)?, js::stringify(&runes)?);
    let texts = texts(&inputs, &items, &effects, &passives, &mut warnings)?;
    let evidence = evidence(&inputs, english_table(&inputs)?, &items, &runes);
    review(Draft {
        champions: &mut champions_file,
        items: &mut items_file,
        runes: &mut runes_file,
        kits: &mut sheets.kits,
        gear: &mut sheets.gear,
        texts: &texts,
        evidence: &evidence,
    });
    let files = Sources {
        champions: champions_file.as_bytes(),
        kits: &sheets.kits,
        gear: &sheets.gear,
        tested: tested::KEPT.as_bytes(),
    };
    progress("working out what each champion usually buys");
    let typical = (options.typical)(&files)?;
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

    write("champions.json", champions_file)?;
    write("items.json", items_file)?;
    write("runes.json", runes_file)?;
    write("summoners.json", js::stringify(&summoners)?)?;
    write_file(&options.out.join(KITS_FILE), &sheets.kits)?;
    write_file(&options.out.join(GEAR_FILE), &sheets.gear)?;
    write_file(&options.out.join(TYPICAL_FILE), &typical)?;
    // Counted from matches the builder never sees (`coach strength`, `coach tested`): they only go
    // along.
    write_file(&options.out.join(STRENGTH_FILE), draft::KEPT.as_bytes())?;
    write_file(&options.out.join(TESTED_FILE), tested::KEPT.as_bytes())?;
    if let Some(progress) = kept::PROGRESS {
        write_file(&options.out.join(PROGRESS_FILE), progress)?;
    }
    // Worked out by hand (`coach force`), and of the patch it names.
    write_file(&options.out.join(FORCE_FILE), force::KEPT.as_bytes())?;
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
    Ok(Report { meta, icon_files, failures, warnings, declared_items })
}
