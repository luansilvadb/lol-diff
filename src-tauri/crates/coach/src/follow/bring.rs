//! What the engine brings to a match, cut short like the purchases: each match only says which of the
//! pages of `pages.rs`, and which spells, go best with the ten that are in it.

use fighters::Sheets;
use serde::{Deserialize, Serialize};

use super::pages::{page_id, rune, Page, Pages, CUTS};
use super::record::Decision;
use super::situation::draft;
use crate::advise::field;
use crate::book::Book;
use crate::effort::Effort;
use crate::judge::{Duels, How};
use crate::parallel;
use crate::perks::{pairs, try_advise_perks, Loadout, Trial};
use crate::signals::situation;
use crate::tested::Allowed;
use crate::typical::Typical;

/// Runes of the keystone's tree; the two after them are of the second one.
const PRIMARY: usize = 4;

/// What the engine brings, and what each of the others is worth, in seconds of fighting a minute.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bringing {
    pub page: Page,
    /// By keystone, its best page: those the engine chooses among, and the one that was taken.
    pub keystones: Vec<(u32, f64)>,
    /// By keystone and second tree (`page_id`): the engine's page and the one that was taken.
    pub pages: Vec<(u32, f64)>,
    /// By each lesser rune that was taken, what the page of its keystone gains with it in its row.
    pub lesser: Vec<(u32, f64)>,
    /// By both spells, with the page it brings.
    pub spells: Vec<(Vec<u32>, f64)>,
}

fn best<T: Clone>(all: &[(T, f64)]) -> Option<&(T, f64)> {
    // The first of equals, which the search liked better.
    all.iter().reduce(|a, b| if b.1 > a.1 { b } else { a })
}

/// `page` with `id` where the rune of its row is, or in its last place where no rune is of that row.
fn with(sheets: &Sheets, page: &Page, (at, id): (usize, u32)) -> Option<Loadout> {
    let row = rune(sheets, id)?.row;
    let mut out = Loadout::from(page);
    let places = if at < PRIMARY {
        1..PRIMARY
    } else {
        PRIMARY..out.runes.len()
    };
    let same = |place: &usize| rune(sheets, out.runes[*place]).is_some_and(|one| one.row == row);
    let place = places.clone().find(same).or(places.last())?;
    *out.runes.get_mut(place)? = id;
    Some(out)
}

/// Each lesser rune of `mine`, which of the two pages it goes into (the engine's of its keystone, or
/// of its keystone and tree), and that page with the rune in it.
fn lesser(
    sheets: &Sheets,
    [keystone, both]: [Option<&Page>; 2],
    mine: &[u32],
) -> Vec<(u32, usize, Loadout)> {
    let one = |(at, &id): (usize, &u32)| {
        let second = usize::from(at >= PRIMARY);
        let base = [keystone, both][second]?;
        Some((id, second, with(sheets, base, (at, id))?))
    };
    mine.iter().enumerate().skip(1).filter_map(one).collect()
}

/// Where a lesser rune is held against others: the same keystone and the same row of a tree, apart
/// for the second tree, as what the engine says of it is over the page of that keystone.
pub fn lesser_row(sheets: &Sheets, runes: &[u32], id: u32) -> Option<usize> {
    let (keystone, at) = (*runes.first()?, runes.iter().position(|&one| one == id)?);
    let rune = rune(sheets, id)?;
    let second = usize::from(at >= PRIMARY) * 100_000;
    let row = second + rune.tree as usize * 10 + usize::from(rune.row);
    Some(keystone as usize * 1_000_000 + row)
}

fn bring(book: &Book, one: &Decision, pages: &Pages, duels: &Duels) -> Option<Bringing> {
    let known = draft(one);
    let how = How {
        duels: Some(duels.clone()),
        ..How::default()
    };
    let judge = field(book, &known, how, 1)?;
    let around = situation(&judge, &known, 0.0);
    let mut trial = Trial::new(&judge, &around, CUTS, 1);
    let mut values = |all: Vec<Loadout>| -> Vec<(Loadout, f64)> {
        trial.learn(&all);
        let value = |one: Loadout| {
            let value = trial.value(&one).total();
            (one, value)
        };
        all.into_iter().map(value).collect()
    };
    let paged = values(pages.told.iter().map(Loadout::from).collect());
    let (first, value) = best(&paged)?.clone();
    let spells = pairs(one.lane(), &Allowed::to_me(&judge)).into_iter();
    let with_spells = |spells| Loadout {
        spells,
        ..first.clone()
    };
    let spells = values(spells.map(with_spells).collect());
    let told = best(&spells).map_or_else(|| first.clone(), |(one, _)| one.clone());

    let sheets = book.sheets;
    let id = page_id(sheets, &one.runes);
    let [keystone, both] = pages.of(sheets, id);
    let by_keystone = |(page, value): &(Loadout, f64)| Some((page.keystone()?, *value));
    let mut keystones: Vec<(u32, f64)> = paged.iter().filter_map(by_keystone).collect();
    let mut worth = |page: Option<&Page>| Some(values(vec![page?.into()]).first()?.1);
    if !keystones.iter().any(|(other, _)| *other == id / 10_000) {
        keystones.extend(worth(keystone).map(|value| (id / 10_000, value)));
    }
    let mine = page_id(sheets, &first.runes);
    let mut brought = vec![(mine, value)];
    if id != mine {
        brought.extend(worth(both).map(|value| (id, value)));
    }
    // The page a rune went into is worth as much as its keystone is: only what it gains there is
    // of the rune.
    let taken = lesser(sheets, [keystone, both], &one.runes);
    let bases = [worth(keystone), worth(both)];
    let swapped = values(taken.iter().map(|(.., page)| page.clone()).collect());
    let gain = |(&(id, second, _), with): (&(u32, usize, Loadout), (Loadout, f64))| {
        Some((id, with.1 - bases[second]?))
    };
    let lesser = taken.iter().zip(swapped).filter_map(gain).collect();
    Some(Bringing {
        page: told.into(),
        keystones,
        pages: brought,
        lesser,
        spells: spells
            .into_iter()
            .map(|(one, value)| (one.spells, value))
            .collect(),
    })
}

/// What the engine brings to each of these matches, choosing among the `told` of `pages`.
pub fn brings(
    (sheets, typical): (&Sheets, &Typical),
    all: &[(&Decision, &Pages)],
    duels: &Duels,
    threads: usize,
) -> Vec<Option<Bringing>> {
    let book = Book::new(sheets, typical);
    parallel::map(threads, all, |(one, pages)| bring(&book, one, pages, duels))
}

/// What the app would tell to bring to each of these matches, with nothing cut short.
pub fn brought_in_full(
    (sheets, typical): (&Sheets, &Typical),
    all: &[&Decision],
    threads: usize,
) -> Vec<Option<Page>> {
    let mut effort = Effort::default();
    effort.planner.threads = 1;
    parallel::map(threads, all, |one| {
        let page = try_advise_perks(sheets, typical, &draft(one), &effort);
        let page = page.ok()?.page;
        Some(Page {
            runes: page.runes,
            shards: page.shards,
            spells: page.spells,
        })
    })
}
