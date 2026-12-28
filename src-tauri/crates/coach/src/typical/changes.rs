//! What of a table is still good with other sheets, and what became of the rest.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::measured::Entry;
use super::plan::{differ, too_soon};
use super::{lane_name, Build, Typical};
use crate::book::Book;
use crate::perks::{pairs, shards};
use crate::skills::{finished_first, place, Course, Rules};
use crate::tested::Allowed;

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

/// Whether real players have tried everything in it.
fn tried(book: &Book, entry: &Entry, build: &Build) -> bool {
    let allowed = Allowed::to(book, &entry.champion, entry.lane);
    if allowed.anything() {
        return true;
    }
    let spells = pairs(entry.lane, &allowed);
    let first = finished_first(&build.skills);
    let allowed = allowed.choosing(build.runes.first().copied(), None);
    let together = first.is_none_or(|first| allowed.finishes(first, &build.order));
    let allowed = allowed.choosing(build.runes.first().copied(), first);
    together
        && allowed.order(&build.order)
        && build.start.iter().all(|&id| allowed.item(id))
        && (build.shards.is_empty() || shards(&allowed).contains(&build.shards))
        && build.ties.iter().all(|tied| allowed.order(&tied.order))
        && build.runes.iter().all(|&id| allowed.rune(id))
        && (build.spells.is_empty() || spells.contains(&build.spells))
        && ranked(book, entry, &build.skills)
}

/// Whether real players have tried its order of the abilities.
fn ranked(book: &Book, entry: &Entry, order: &str) -> bool {
    let keys = Allowed::to(book, &entry.champion, entry.lane).keys();
    let champion = book.champion(&entry.champion);
    let (Some(keys), Some(champion), false) = (keys, champion, order.is_empty()) else {
        return true;
    };
    let course = Course::new(Rules::of(champion), [0; 4], 1);
    let order: Vec<usize> = order.chars().filter_map(place).collect();
    // Asked of one order alone, what was tried of the first levels lets it through for want of another.
    let tried = course.tried(keys, &course.plain());
    tried.is_none_or(|tried| tried.contains(&order))
}

/// Whether everything in it is still in the game, can still be held together and is sold by then.
fn good(book: &Book, build: &Build) -> bool {
    let items = build.start.iter().chain(&build.order);
    let known = |id: &u32| book.catalog.get(*id).is_some();
    let rune = |id: &u32| book.sheets.runes().any(|rune| rune.id == *id);
    let whole = !build.order.is_empty() && items.clone().all(known);
    let runes = build.runes.iter().all(rune) && !too_soon(book, build);
    whole && book.catalog.legal(&build.order) && runes
}

/// The builds `before` has for `entries` that the sheets of `book` still allow. They come without
/// their ties, which are filled in at the end: the rounds are fought against the orders alone, and
/// a table begun from itself would otherwise see another world than the one it settled in.
pub(super) fn still_good(
    book: &Book,
    before: &Typical,
    entries: &[Entry],
) -> BTreeMap<String, BTreeMap<String, Build>> {
    let mut kept: BTreeMap<String, BTreeMap<String, Build>> = BTreeMap::new();
    for entry in entries {
        let build = before.own(&entry.champion, entry.lane);
        let still = |build: &&Build| good(book, build) && tried(book, entry, build);
        if let Some(build) = build.filter(still) {
            let lanes = kept.entry(entry.champion.clone()).or_default();
            let ties = Vec::new();
            lanes.insert(lane_name(entry.lane).to_string(), Build { ties, ..build.clone() });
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
