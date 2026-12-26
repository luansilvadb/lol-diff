//! The call for one match.

use advisor::{paired, sketch, Config};
use fighters::Sheets;
use serde::{Deserialize, Serialize};

use super::depth::Depth;
use super::outside::unseen;
use super::page::{Loadout, Trees};
use super::search::{again, search, Found};
use super::trial::Trial;
use crate::advise::{question, Question};
use crate::book::Book;
use crate::effort::Effort;
use crate::future::Perks;
use crate::known::Match;
use crate::problem::Problem;
use crate::typical::Typical;

/// Times the page is chosen: for the usual purchases, and again for those the first page leads to.
/// The README shows that a third time changes nothing.
const PASSES: usize = 2;
/// The path only has to say what is held around each minute: half of what a recommendation asks.
const BUDGET: usize = 1200;

/// A page the game accepts, with the two spells.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    /// The trees, the keystone's first.
    pub trees: [u32; 2],
    /// The keystone, the other three of its tree by row, and the two of the second tree by row.
    pub runes: Vec<u32>,
    /// One of each row.
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
}

/// What to bring to a match.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerkAdvice {
    pub page: Page,
    /// Seconds of fighting a minute, over the whole match, that it brings over the same shards and
    /// spells with no rune at all.
    pub gain: f64,
    /// Where that comes from: lane trades, encounters, team fights, and what no fight
    /// shows (gold, speed, health in the lane).
    pub parts: [f64; 4],
    /// The best page with another keystone, and how many seconds a minute behind it is.
    pub second: Option<(Page, f64)>,
    /// Runes of the page that do something nobody could weigh: vision, towers and the like. Those
    /// that do nothing else are only there to fill it.
    pub unseen: Vec<u32>,
    /// The purchases it was chosen for.
    pub order: Vec<u32>,
    /// Questions asked to the judge.
    pub calls: usize,
}

/// The runes, shards and spells to bring to this match. `None` when no sheet describes my
/// champion. The same match always gets the same answer.
pub fn advise_perks(sheets: &Sheets, typical: &Typical, known: &Match) -> Option<PerkAdvice> {
    advise_perks_with(sheets, typical, known, &Effort::default())
}

/// `advise_perks` with a say in how much work it may take.
pub fn advise_perks_with(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<PerkAdvice> {
    try_advise_perks(sheets, typical, known, effort).ok()
}

/// `advise_perks_with`, telling why when there is no answer.
pub fn try_advise_perks(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Result<PerkAdvice, Problem> {
    let mut all = settle_perks(sheets, typical, known, effort, PASSES).ok_or(Problem::NoSheet)?;
    effort.stop.unless(all.pop().unwrap_or_default())
}

/// The path of purchases for what I bring now.
fn path(book: &Book, asked: &Question, threads: usize) -> (Vec<u32>, usize) {
    let config = Config {
        threads,
        budget: BUDGET,
        candidates: 8,
        boots_candidates: 2,
        finalists: 3,
        changes: 6,
    };
    let advice = sketch(&book.catalog, &asked.judge, &asked.request, &config);
    (advice.order, advice.calls)
}

/// The answer after each pass over the page and the path. For development: how fast it settles.
pub fn settle_perks(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
    passes: usize,
) -> Option<Vec<PerkAdvice>> {
    let book = Book::new(sheets, typical);
    let trees = Trees::new(sheets);
    let threads = effort.planner.threads;
    let mut asked = question(&book, known, effort.how(), effort.lineups)?;
    let mut out: Vec<PerkAdvice> = Vec::new();
    let mut before: Option<Found> = None;
    for _ in 0..passes {
        let player = &asked.request.player;
        let (order, mut calls) = match &before {
            None => (asked.judge.me.usual_order(&book, player), 0),
            Some(_) => path(&book, &asked, threads),
        };
        let me = asked.judge.me.following(&book, player, &order);
        asked.judge = asked.judge.with_me(me);
        let depth = match &before {
            None => Depth::FIRST,
            Some(_) => Depth::LAST,
        };
        let situation = &asked.request.situation;
        let mut trial = Trial::new(&asked.judge, situation, depth.cuts, threads);
        let mut found = match &before {
            None => search(&mut trial, &trees, &usual(&asked), &depth),
            Some(before) => again(&mut trial, &trees, before, &depth),
        };
        let best = found.pages.first()?.0.clone();
        let bare = Loadout {
            runes: Vec::new(),
            ..best.clone()
        };
        trial.learn(std::slice::from_ref(&bare));
        let (value, nothing) = (trial.value(&best), trial.value(&bare));
        calls += trial.calls + out.last().map_or(0, |last| last.calls);
        let second = found.pages.get(1);
        let [lane, encounters, teams] =
            paired(value.scenes, nothing.scenes, |with, without| with - without);
        out.push(PerkAdvice {
            gain: value.total() - nothing.total(),
            parts: [lane, encounters, teams, value.outside - nothing.outside],
            second: second.map(|(page, worth)| (told(sheets, page), value.total() - worth)),
            unseen: sheets
                .runes()
                .filter(|rune| best.runes.contains(&rune.id) && unseen(rune))
                .map(|rune| rune.id)
                .collect(),
            page: told(sheets, &best),
            order,
            calls,
        });
        found.known = trial.into_known();
        let me = asked.judge.me.with_perks(Perks {
            runes: best.runes,
            shards: best.shards,
            spells: best.spells,
            ..asked.judge.me.perks.clone()
        });
        asked.judge = asked.judge.with_me(me);
        before = Some(found);
    }
    Some(out)
}

/// What the table says I bring.
fn usual(asked: &Question) -> Loadout {
    let perks = &asked.judge.me.perks;
    Loadout {
        runes: perks.runes.clone(),
        shards: perks.shards.clone(),
        spells: perks.spells.clone(),
    }
}

fn told(sheets: &Sheets, page: &Loadout) -> Page {
    let tree = |at: usize| {
        let id = page.runes.get(at);
        let sheet = sheets.runes().find(|rune| Some(&rune.id) == id);
        sheet.map_or(0, |rune| rune.tree)
    };
    Page {
        trees: [tree(0), tree(4)],
        runes: page.runes.clone(),
        shards: page.shards.clone(),
        spells: page.spells.clone(),
    }
}
