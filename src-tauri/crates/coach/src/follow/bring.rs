//! What the engine brings to a match, cut short like the purchases: the best page of each keystone is
//! looked for once for a champion in a lane, and each match only says which of them, and which spells,
//! go best with the ten that are in it.

use advisor::Lane;
use fighters::Sheets;
use serde::{Deserialize, Serialize};

use super::record::Decision;
use super::situation::draft;
use crate::advise::field;
use crate::book::Book;
use crate::effort::Effort;
use crate::judge::{How, MatchJudge};
use crate::known::{Match, Seat};
use crate::parallel;
use crate::perks::{pairs, search, try_advise_perks, Depth, Loadout, Trees, Trial};
use crate::signals::situation;
use crate::tested::Allowed;
use crate::typical::Typical;

/// To find the page of each keystone. As for the table, and for all the keystones there are.
const PAGES: Depth = Depth {
    pages: 24,
    pairs: 2,
    keystones: 6,
    told: 0,
    ..Depth::FIRST
};
/// A match is cut in the lanes and what comes after them.
const CUTS: &[f64] = &[0.0, 9.0, 60.0];

/// A page of six runes with the spells of the table.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
}

/// What the engine brings, and what each of the others is worth, in seconds of fighting a minute.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bringing {
    pub page: Page,
    /// By keystone, its best page.
    pub keystones: Vec<(u32, f64)>,
    /// By both spells, with the page it brings.
    pub spells: Vec<(Vec<u32>, f64)>,
}

impl From<Loadout> for Page {
    fn from(one: Loadout) -> Page {
        Page {
            runes: one.runes,
            shards: one.shards,
            spells: one.spells,
        }
    }
}

impl From<&Page> for Loadout {
    fn from(one: &Page) -> Loadout {
        Loadout {
            runes: one.runes.clone(),
            shards: one.shards.clone(),
            spells: one.spells.clone(),
        }
    }
}

fn usual(judge: &MatchJudge) -> Loadout {
    let perks = &judge.me.perks;
    Loadout {
        runes: perks.runes.clone(),
        shards: perks.shards.clone(),
        spells: perks.spells.clone(),
    }
}

fn pages(book: &Book, champion: &str, lane: Lane) -> Vec<Page> {
    let known = Match {
        me: Seat::at(champion, lane),
        ..Match::default()
    };
    let Some(judge) = field(book, &known, How::default(), 1) else {
        return Vec::new();
    };
    let trees = Trees::new(book.sheets, &Allowed::to_me(&judge));
    let around = situation(&judge, &known, 0.0);
    let mut trial = Trial::new(&judge, &around, PAGES.cuts, 1);
    let order = judge.me.usual_order(book, &judge.me.player);
    let found = search(&mut trial, &trees, &usual(&judge), &order, &PAGES);
    found
        .pages
        .into_iter()
        .map(|(page, _)| page.into())
        .collect()
}

/// The best page of each keystone, for each champion in a lane.
pub fn pages_of(
    (sheets, typical): (&Sheets, &Typical),
    all: &[(String, Lane)],
    threads: usize,
) -> Vec<Vec<Page>> {
    let book = Book::new(sheets, typical);
    parallel::map(threads, all, |(champion, lane)| {
        pages(&book, champion, *lane)
    })
}

fn best<T: Clone>(all: &[(T, f64)]) -> Option<&(T, f64)> {
    // The first of equals, which the search liked better.
    all.iter().reduce(|a, b| if b.1 > a.1 { b } else { a })
}

fn bring(book: &Book, one: &Decision, pages: &[Page]) -> Option<Bringing> {
    let known = draft(one);
    let judge = field(book, &known, How::default(), 1)?;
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
    let paged = values(pages.iter().map(Loadout::from).collect());
    let (first, _) = best(&paged)?;
    let spells = pairs(one.lane(), &Allowed::to_me(&judge)).into_iter();
    let spells = values(
        spells
            .map(|spells| Loadout {
                spells,
                ..first.clone()
            })
            .collect(),
    );
    let told = best(&spells).map_or_else(|| first.clone(), |(one, _)| one.clone());
    let keystones = paged.iter();
    Some(Bringing {
        page: told.into(),
        keystones: keystones
            .filter_map(|(page, value)| Some((page.keystone()?, *value)))
            .collect(),
        spells: spells
            .into_iter()
            .map(|(one, value)| (one.spells, value))
            .collect(),
    })
}

/// What the engine brings to each of these matches, choosing among `pages`.
pub fn brings(
    (sheets, typical): (&Sheets, &Typical),
    all: &[(&Decision, &[Page])],
    threads: usize,
) -> Vec<Option<Bringing>> {
    let book = Book::new(sheets, typical);
    parallel::map(threads, all, |(one, pages)| bring(&book, one, pages))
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
