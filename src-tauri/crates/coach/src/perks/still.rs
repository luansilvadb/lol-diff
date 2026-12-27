//! Whether a page chosen for another match is still good for this one.

use fighters::Sheets;

use super::advice::{Page, PerkAdvice};
use super::depth::Depth;
use super::page::Loadout;
use super::trial::Trial;
use crate::advise::opening;
use crate::book::Book;
use crate::effort::Effort;
use crate::known::Match;
use crate::typical::Typical;

fn loadout(page: &Page) -> Loadout {
    Loadout {
        runes: page.runes.clone(),
        shards: page.shards.clone(),
        spells: page.spells.clone(),
    }
}

/// How many seconds of fighting a minute `page` is behind the one of `advice` in this match, by the
/// measure that one was chosen by and with its purchases. `None` when no sheet describes my
/// champion.
pub fn perks_behind(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
    page: &Page,
    advice: &PerkAdvice,
) -> Option<f64> {
    let book = Book::new(sheets, typical);
    let asked = opening(&book, known, effort.how(), effort.lineups)?;
    let me = &asked.judge.me;
    let me = me.following(&book, &asked.request.player, &advice.order);
    let judge = asked.judge.with_me(me);
    let threads = effort.planner.threads;
    let mut trial = Trial::new(&judge, &asked.request.situation, Depth::LAST.cuts, threads);
    let (old, new) = (loadout(page), loadout(&advice.page));
    trial.learn(&[old.clone(), new.clone()]);
    Some(trial.value(&new).total() - trial.value(&old).total())
}
