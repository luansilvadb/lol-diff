//! Which champions there are: the client's list, without what is not a champion, checked against
//! the files the champion folder holds.

use std::collections::HashSet;

use gamedata::FALLBACK_LOCALE;
use serde::Deserialize;

use super::champion::Summary;
use super::{json, urls};
use crate::source::Source;
use crate::{js, Error, Result};

/// Above this the list holds other game modes' copies and placeholders.
const LAST_ID: i64 = 9999;
/// Champions whose alias differs in case from the id the app has saved.
const RENAMED: [(&str, &str); 1] = [("FiddleSticks", "Fiddlesticks")];

pub(super) struct Named {
    pub id: String,
    pub alias: String,
    pub key: u32,
}

#[derive(Deserialize)]
struct Listed {
    name: String,
}

fn named(summary: Summary) -> Option<Named> {
    let key = u32::try_from(summary.id).ok().filter(|_| (1..=LAST_ID).contains(&summary.id))?;
    if summary.alias.contains('_') {
        return None;
    }
    let renamed = RENAMED.iter().find(|(alias, _)| *alias == summary.alias);
    let id = renamed.map_or(summary.alias.as_str(), |(_, id)| id).to_string();
    Some(Named { id, alias: summary.alias, key })
}

// Champions that may lack a file before the folder reads as still being filled: one in twenty,
// and always the one released today.
fn allowed_absent(champions: usize) -> usize {
    (champions / 20).max(1)
}

/// The champions that have a file, in the order the database lists them.
pub(super) fn listed(source: &dyn Source, patch: &str, warnings: &mut Vec<String>) -> Result<Vec<Named>> {
    let url = urls::client_file(patch, FALLBACK_LOCALE, "champion-summary.json");
    let mut all: Vec<Named> = json::<Vec<Summary>>(source, &url)?.into_iter().filter_map(named).collect();
    all.sort_by(|a, b| js::utf16_order(&a.id, &b.id));
    let folder = urls::listing(patch, &urls::champion_files_path());
    let files: HashSet<String> = json::<Vec<Listed>>(source, &folder)?.into_iter().map(|file| file.name).collect();
    let total = all.len();
    let (listed, absent): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| files.contains(&format!("{}.json", c.key)));
    if listed.is_empty() || absent.len() > allowed_absent(total) {
        let such = absent.first().map_or("", |champion| champion.id.as_str());
        let reason = format!("{} of {total} champions have no file yet, such as {such}", absent.len());
        return Err(Error::Source { url: folder, reason });
    }
    let without = |c: Named| format!("CommunityDragon has no champion file for {} ({})", c.id, c.key);
    warnings.extend(absent.into_iter().map(without));
    Ok(listed)
}
