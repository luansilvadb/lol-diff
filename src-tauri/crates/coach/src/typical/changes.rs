//! What of a table is still good with other sheets, and what became of the rest.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::measured::Entry;
use super::plan::differ;
use super::{lane_name, Build, Typical};
use crate::book::Book;

/// A build that is not what it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    pub champion: String,
    /// As `gamedata::ROLES` names it.
    pub lane: String,
    /// `None` for one that was not in the table before, and for one that is not any more.
    pub before: Option<Build>,
    pub after: Option<Build>,
}

/// Whether everything in it is still in the game and can still be held together.
fn good(book: &Book, build: &Build) -> bool {
    let items = build.start.iter().chain(&build.order);
    let known = |id: &u32| book.catalog.get(*id).is_some();
    let rune = |id: &u32| book.sheets.runes().any(|rune| rune.id == *id);
    let whole = !build.order.is_empty() && items.clone().all(known);
    whole && book.catalog.legal(&build.order) && build.runes.iter().all(rune)
}

/// The builds `before` has for `entries` that the sheets of `book` still allow.
pub(super) fn still_good(
    book: &Book,
    before: &Typical,
    entries: &[Entry],
) -> BTreeMap<String, BTreeMap<String, Build>> {
    let mut kept: BTreeMap<String, BTreeMap<String, Build>> = BTreeMap::new();
    for entry in entries {
        let build = before.own(&entry.champion, entry.lane);
        if let Some(build) = build.filter(|build| good(book, build)) {
            let lanes = kept.entry(entry.champion.clone()).or_default();
            lanes.insert(lane_name(entry.lane).to_string(), build.clone());
        }
    }
    kept
}

/// Every build that begins with other items, or goes with other runes, spells or abilities.
pub(super) fn changes(before: &Typical, after: &Typical) -> Vec<Change> {
    let find = |table: &Typical, champion: &str, lane: &str| -> Option<Build> {
        table.builds.get(champion)?.get(lane).cloned()
    };
    let names = |table: &Typical| -> Vec<(String, String)> {
        let all = table.builds.iter();
        let pairs = all.flat_map(|(champion, lanes)| {
            let lanes = lanes.keys().cloned();
            lanes.map(|lane| (champion.clone(), lane))
        });
        pairs.collect()
    };
    let mut all = names(before);
    all.extend(names(after));
    all.sort_unstable();
    all.dedup();
    let change = |(champion, lane): (String, String)| {
        let (old, new) = (
            find(before, &champion, &lane),
            find(after, &champion, &lane),
        );
        let same = match (&old, &new) {
            (Some(old), Some(new)) => !differ(old, new),
            _ => false,
        };
        (!same).then_some(Change {
            champion,
            lane,
            before: old,
            after: new,
        })
    };
    all.into_iter().filter_map(change).collect()
}
