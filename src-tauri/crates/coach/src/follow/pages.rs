//! The pages a match chooses among, and those only valued: looked for once for a champion in a lane.
//! What people take has to have a value whether or not the engine would ever tell it.

use std::collections::BTreeMap;

use advisor::Lane;
use fighters::Sheets;
use gamedata::gear::RuneSheet;
use serde::{Deserialize, Serialize};

use crate::advise::field;
use crate::book::Book;
use crate::judge::{How, MatchJudge};
use crate::known::{Match, Seat};
use crate::parallel;
use crate::perks::{search, Depth, Loadout, Trees, Trial};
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
/// The same with no keystone left out.
const EVERY: Depth = Depth {
    pages: usize::MAX,
    keystones: usize::MAX,
    ..PAGES
};
/// Pairs of a second tree valued whole, of those that look best.
const PAIRS: usize = 3;
/// A match is cut in the lanes and what comes after them.
pub(super) const CUTS: &[f64] = &[0.0, 9.0, 60.0];

/// A page of six runes with the spells of the table.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pages {
    /// The best page of each keystone looked at closely: the engine chooses among these.
    pub told: Vec<Page>,
    /// One for each other keystone, and for each second tree people take with a keystone. They are
    /// only valued, never chosen.
    pub beside: Vec<Page>,
}

/// A champion in a lane, and the keystones with a second tree people take there (`page_id`).
pub type Place = (String, Lane, Vec<u32>);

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

pub(super) fn rune(sheets: &Sheets, id: u32) -> Option<&RuneSheet> {
    sheets.runes().find(|rune| rune.id == id)
}

/// The keystone and the second tree as one number.
pub fn page_id(sheets: &Sheets, runes: &[u32]) -> u32 {
    let second = runes.get(4).and_then(|&id| rune(sheets, id));
    runes.first().map_or(0, |keystone| keystone * 10_000) + second.map_or(0, |rune| rune.tree)
}

impl Pages {
    /// The page of the keystone of `id` (`page_id`), and the one with its second tree too.
    pub(super) fn of(&self, sheets: &Sheets, id: u32) -> [Option<&Page>; 2] {
        let all = || self.told.iter().chain(&self.beside);
        let keystone = id / 10_000;
        [
            all().find(|page| page.runes.first() == Some(&keystone)),
            all().find(|page| page_id(sheets, &page.runes) == id),
        ]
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

/// What each rune brings by itself, to tell which pairs of a tree are worth a whole look.
fn alone(trial: &mut Trial, trees: &Trees, from: &Loadout) -> BTreeMap<u32, f64> {
    let ids = trees.all();
    let one = |&id: &u32| Loadout {
        runes: vec![id],
        ..from.clone()
    };
    let values = trial.glance(&ids.iter().map(one).collect::<Vec<_>>());
    ids.into_iter().zip(values).collect()
}

/// `base` with the best pair of the second tree of `id`.
fn second(
    (sheets, trial): (&Sheets, &mut Trial),
    promising: &[Vec<u32>],
    base: &Page,
    id: u32,
) -> Option<Page> {
    let fits = |runes: &&Vec<u32>| page_id(sheets, runes) == id;
    let with = |runes: &Vec<u32>| {
        let mut page = Loadout::from(base);
        page.runes.truncate(4);
        page.runes.extend_from_slice(runes.get(4..)?);
        Some(page)
    };
    let tried = promising.iter().filter(fits).take(PAIRS);
    let tried: Vec<Loadout> = tried.filter_map(with).collect();
    trial.learn(&tried);
    let value = |page: &Loadout| trial.value(page).total();
    let best = tried.iter().max_by(|a, b| value(a).total_cmp(&value(b)));
    best.cloned().map(Page::from)
}

fn pages(book: &Book, (champion, lane, taken): &Place) -> Pages {
    let known = Match {
        me: Seat::at(champion, *lane),
        ..Match::default()
    };
    let Some(judge) = field(book, &known, How::default(), 1) else {
        return Pages::default();
    };
    let trees = Trees::new(book.sheets, &Allowed::to_me(&judge));
    let around = situation(&judge, &known, 0.0);
    let mut trial = Trial::new(&judge, &around, PAGES.cuts, 1);
    let order = judge.me.usual_order(book, &judge.me.player);
    let from = usual(&judge);
    let mut find = |depth: &Depth| -> Vec<Page> {
        let found = search(&mut trial, &trees, &from, &order, depth);
        found.pages.into_iter().map(|(p, _)| p.into()).collect()
    };
    let (told, mut beside) = (find(&PAGES), find(&EVERY));
    beside.retain(|one| !told.iter().any(|t| t.runes.first() == one.runes.first()));
    let mut out = Pages { told, beside };
    let spells = out.told.first().map(Loadout::from).unwrap_or_default();
    let solo = alone(&mut trial, &trees, &spells);
    let promising = trees.promising(&solo, usize::MAX);
    for &id in taken {
        let [Some(base), None] = out.of(book.sheets, id) else {
            continue;
        };
        let base = base.clone();
        let found = second((book.sheets, &mut trial), &promising, &base, id);
        out.beside.extend(found);
    }
    out
}

/// The pages of each champion in a lane.
pub fn pages_of(
    (sheets, typical): (&Sheets, &Typical),
    all: &[Place],
    threads: usize,
) -> Vec<Pages> {
    let book = Book::new(sheets, typical);
    parallel::map(threads, all, |place| pages(&book, place))
}
