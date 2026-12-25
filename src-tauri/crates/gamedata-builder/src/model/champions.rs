//! The champions of the game: each one's file in every language of the client and its record in
//! the game's files.

use std::collections::HashMap;

use super::champion::{ClientChampion, GameDamage};
use super::record::{champion_record, ChampionRecord};
use super::roster::{listed, Named};
use super::{lenient, parse, urls};
use crate::source::{get_all, Source};
use crate::{Error, Result};
use gamedata::{DATA_LOCALES, FALLBACK_LOCALE};

/// Champion files asked for at a time.
const AT_ONCE: usize = 8;
/// Share of the champions that may lack a field the game leaves out at its default. More than
/// that and the field is gone, not default.
const MAX_ABSENT: f64 = 0.25;
const LABEL: &str = "CommunityDragon champions";

/// What does not change with the language.
pub struct SourceChampion {
    pub id: String,
    pub key: u32,
    pub record: ChampionRecord,
    /// The game's file of the champion as it came, which the combat sheet is read from.
    pub bin: Vec<u8>,
}

/// By champion id.
pub type ChampionFiles = HashMap<String, ClientChampion>;

pub struct Champions {
    /// In the order the database lists them.
    pub all: Vec<SourceChampion>,
    pub english: ChampionFiles,
    /// Per app language; None for the one that is English.
    pub translations: Vec<(&'static str, Option<ChampionFiles>)>,
}

/// What was read of one champion: the client's file, the record and the record's bytes.
type ReadFiles = (ClientChampion, ChampionRecord, Vec<u8>);

// Both files of one champion, in the order of `listed`.
fn read(
    source: &dyn Source,
    patch: &str,
    listed: &[Named],
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, ReadFiles>> {
    let files: Vec<String> = listed.iter().map(|c| urls::champion_file(patch, FALLBACK_LOCALE, c.key)).collect();
    let records: Vec<String> = listed.iter().map(|c| urls::champion_record(patch, &c.alias)).collect();
    let mut files = get_all(source, &[files, records].concat(), AT_ONCE)?;
    let records = files.split_off(listed.len());
    let parsed = listed.iter().zip(files.into_iter().zip(records)).map(|(champion, (file, bin))| {
        let both = parse::<ClientChampion>(&file)
            .and_then(|file| Ok((file, champion_record(&bin, &champion.alias)?)))
            .map(|(file, record)| (file, record, bin));
        (champion.id.clone(), both)
    });
    lenient::keep_readable(LABEL, &urls::champions_folder(patch, FALLBACK_LOCALE), parsed, warnings)
}

fn check_absent(patch: &str, all: &[SourceChampion]) -> Result<()> {
    let mut lacking: Vec<(&str, usize)> = Vec::new();
    for field in all.iter().flat_map(|champion| &champion.record.absent) {
        match lacking.iter_mut().find(|(name, _)| name == field) {
            Some((_, count)) => *count += 1,
            None => lacking.push((field, 1)),
        }
    }
    match lacking.into_iter().find(|&(_, count)| count as f64 > all.len() as f64 * MAX_ABSENT) {
        Some((field, count)) => {
            let reason = format!("the records of {count} of {} champions have no value of {field}", all.len());
            Err(Error::Shape { url: urls::champions_folder(patch, FALLBACK_LOCALE), reason })
        }
        None => Ok(()),
    }
}

fn translated(
    source: &dyn Source,
    patch: &str,
    locale: &str,
    all: &[SourceChampion],
    warnings: &mut Vec<String>,
) -> Result<ChampionFiles> {
    let files: Vec<String> = all.iter().map(|c| urls::champion_file(patch, locale, c.key)).collect();
    let answers = get_all(source, &files, AT_ONCE)?;
    let parsed = all.iter().zip(answers).map(|(champion, file)| (champion.id.clone(), parse(&file)));
    lenient::keep_readable(&format!("{LABEL} ({locale})"), &urls::champions_folder(patch, locale), parsed, warnings)
}

pub(super) fn load(source: &dyn Source, patch: &str, warnings: &mut Vec<String>) -> Result<Champions> {
    let listed = listed(source, patch, warnings)?;
    let mut read = read(source, patch, &listed, warnings)?;
    let (mut all, mut english) = (Vec::new(), HashMap::new());
    for Named { id, key, .. } in listed {
        let Some((file, record, bin)) = read.remove(&id) else { continue };
        if let GameDamage::Other(name) = &file.tactical_info.damage_type {
            warnings.push(format!("{LABEL}: {id} has the damage type \"{name}\", which is not known"));
        }
        english.insert(id.clone(), file);
        all.push(SourceChampion { id, key, record, bin });
    }
    check_absent(patch, &all)?;
    let translations = DATA_LOCALES
        .iter()
        .map(|&(lang, locale)| {
            let files = (locale != FALLBACK_LOCALE).then(|| translated(source, patch, locale, &all, warnings));
            Ok((lang, files.transpose()?))
        })
        .collect::<Result<_>>()?;
    Ok(Champions { all, english, translations })
}
