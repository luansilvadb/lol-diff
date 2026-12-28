//! The page and the purchases chosen for each other, a pass at a time.

use advisor::paired;
use fighters::Sheets;

use super::advice::{Page, PerkAdvice};
use super::depth::Depth;
use super::outside::unseen;
use super::page::{Loadout, Trees};
use super::routes::{routes, Route};
use super::search::{again, search, Found};
use super::trial::{Trial, Value};
use crate::advise::{question, Question};
use crate::book::Book;
use crate::effort::Effort;
use crate::known::Match;
use crate::tested::Allowed;
use crate::typical::Typical;

/// The pages of one route, with what the best of them is worth, and worth without its runes.
struct Weighed {
    found: Found,
    order: Vec<u32>,
    best: Value,
    bare: Value,
    calls: usize,
}

/// The pages of `before` improved with these purchases or, the first time, the best ones there are.
fn weigh(
    asked: &Question,
    route: &Route,
    trees: &Trees,
    before: Option<&Found>,
    threads: usize,
) -> Option<Weighed> {
    let depth = before.map_or(Depth::FIRST, |_| Depth::LAST);
    let mut trial = Trial::new(&asked.judge, &asked.request.situation, depth.cuts, threads);
    let mut found = match before {
        None => search(&mut trial, trees, &usual(asked), &route.order, &depth),
        Some(before) => again(&mut trial, trees, &before.of(&route.pages), &depth),
    };
    let best = found.pages.first()?.0.clone();
    let bare = Loadout {
        runes: Vec::new(),
        ..best.clone()
    };
    trial.learn(std::slice::from_ref(&bare));
    let weighed = (trial.value(&best), trial.value(&bare), trial.calls);
    found.known = trial.into_known();
    Some(Weighed {
        found,
        order: route.order.clone(),
        best: weighed.0,
        bare: weighed.1,
        calls: weighed.2,
    })
}

/// The best page of all with its purchases, and those of the others after it.
fn best(all: Vec<Weighed>) -> Option<Weighed> {
    let calls = all.iter().map(|one| one.calls).sum();
    let mut pages: Vec<(Loadout, f64)> = Vec::new();
    for one in &all {
        pages.extend(one.found.pages.iter().cloned());
    }
    pages.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let first = pages.first()?.0.clone();
    let mut all = all.into_iter();
    let mut chosen = all.find(|one| one.found.pages.iter().any(|(page, _)| *page == first))?;
    chosen.found.pages = pages;
    chosen.calls = calls;
    Some(chosen)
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
    let threads = effort.planner.threads;
    let mut asked = question(&book, known, effort.how(), effort.lineups)?;
    let trees = Trees::new(sheets, &Allowed::to_me(&asked.judge));
    let mut out: Vec<PerkAdvice> = Vec::new();
    let mut before: Option<Found> = None;
    for _ in 0..passes {
        let (ways, mut calls) = match &before {
            None => {
                let player = asked.request.player.clone();
                let order = asked.judge.me.usual_order(&book, &player);
                let pages = Vec::new();
                (
                    vec![Route {
                        order,
                        pages,
                        player,
                    }],
                    0,
                )
            }
            Some(before) => {
                let pages: Vec<Loadout> =
                    before.pages.iter().map(|(page, _)| page.clone()).collect();
                let (same, ways, calls) = routes(&book, asked, known, &pages, threads);
                asked = same;
                (ways, calls)
            }
        };
        let mut all = Vec::new();
        for way in &ways {
            let me = asked.judge.me.following(&book, &way.player, &way.order);
            asked.judge = asked.judge.with_me(me);
            all.push(weigh(&asked, way, &trees, before.as_ref(), threads)?);
        }
        let chosen = best(all)?;
        calls += chosen.calls + out.last().map_or(0, |last| last.calls);
        out.push(PerkAdvice {
            calls,
            ..told(sheets, &chosen)
        });
        // The next purchases are those of whoever brings this page.
        let page = &chosen.found.pages.first()?.0;
        asked = asked.bringing(&book, known, page);
        before = Some(chosen.found);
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

fn told(sheets: &Sheets, chosen: &Weighed) -> PerkAdvice {
    let (value, nothing, pages) = (chosen.best, chosen.bare, &chosen.found.pages);
    let [lane, encounters, teams] =
        paired(value.scenes, nothing.scenes, |with, without| with - without);
    let best = pages.first().map(|(page, _)| page.clone());
    let best = best.unwrap_or_default();
    let second = pages.get(1);
    let blind = |rune: &&gamedata::gear::RuneSheet| best.runes.contains(&rune.id) && unseen(rune);
    PerkAdvice {
        page: page(sheets, &best),
        gain: value.proven() - nothing.proven(),
        parts: [lane, encounters, teams, value.outside - nothing.outside],
        second: second.map(|(other, worth)| (page(sheets, other), value.total() - worth)),
        unseen: sheets.runes().filter(blind).map(|rune| rune.id).collect(),
        order: chosen.order.clone(),
        calls: 0,
    }
}

fn page(sheets: &Sheets, page: &Loadout) -> Page {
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
