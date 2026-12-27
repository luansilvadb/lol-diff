//! The purchases each page goes with. Two pages are only told apart by what they are worth with a
//! build that somebody makes with them, and one keystone may ask for another build than the next.

use advisor::{sketch, Config, Player};

use super::page::Loadout;
use crate::advise::Question;
use crate::book::Book;
use crate::future::Perks;
use crate::known::{FreeBoots, Match};
use crate::tested::Allowed;

/// The path only has to say what is held around each minute: half of what a recommendation asks.
const BUDGET: usize = 1200;

/// Purchases, and the pages to be weighed with them.
pub(super) struct Route {
    pub order: Vec<u32>,
    pub pages: Vec<Loadout>,
    /// Me at the start of them.
    pub player: Player,
}

/// The path of purchases for what I bring now, and the questions it took.
fn path(book: &Book, asked: &Question, threads: usize, budget: usize) -> (Vec<u32>, usize) {
    let config = Config {
        threads,
        budget,
        candidates: 8,
        boots_candidates: 2,
        finalists: 3,
        changes: 6,
    };
    let advice = sketch(&book.catalog, &asked.judge, &asked.request, &config);
    (advice.order, advice.calls)
}

impl Question<'_> {
    /// The same with me bringing `page`.
    pub fn bringing(mut self, book: &Book, known: &Match, page: &Loadout) -> Self {
        let player = &mut self.request.player;
        let boots = FreeBoots::of(book.sheets, &page.runes, known.me.score);
        player.free_boots = boots.awaited(&book.catalog, player.minute, &player.owned);
        let me = self.judge.me.with_perks(Perks {
            runes: page.runes.clone(),
            shards: page.shards.clone(),
            spells: page.spells.clone(),
            ..self.judge.me.perks.clone()
        });
        self.judge = self.judge.with_me(me);
        self
    }
}

/// The path of whoever brings the best of `pages`, for all of them that go with it, and one of its
/// own for each of the others, best first. Nearly always one is enough, and a second only has to say
/// whether its page comes out ahead: it takes half the work.
pub(super) fn routes<'b>(
    book: &'b Book<'b>,
    mut asked: Question<'b>,
    known: &Match,
    pages: &[Loadout],
    threads: usize,
) -> (Question<'b>, Vec<Route>, usize) {
    let mut calls = 0;
    let mut out: Vec<Route> = Vec::new();
    for page in pages {
        let me = &asked.judge.me;
        let own = Allowed::to(book, &me.champion, me.lane);
        let own = own.choosing(page.keystone(), me.perks.skills.first());
        if let Some(route) = out.iter_mut().find(|route| own.suits(&route.order)) {
            route.pages.push(page.clone());
            continue;
        }
        asked = asked.bringing(book, known, page);
        asked.allow(known, own);
        let budget = if out.is_empty() { BUDGET } else { BUDGET / 2 };
        let (order, more) = path(book, &asked, threads, budget);
        calls += more;
        out.push(Route {
            pages: vec![page.clone()],
            player: asked.request.player.clone(),
            order,
        });
    }
    (asked, out, calls)
}
