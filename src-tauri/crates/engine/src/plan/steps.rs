//! A recommendation worked out a step at a time, each of a second or two: what to bring, which is
//! the first to have a deadline, then what to buy with it, and then what each item is there for.

use coach::{try_advise, Effort, Problem};

use super::answer::{usual, whole, Plan};
use super::book::Book;
use super::question::ItemQuestion;
use super::shelf::{is_finished, is_start};
use super::why::Whys;
use crate::Db;

/// What came of asking `coach`: nothing at all when it was called off, and nothing to say when no
/// sheet describes the champion.
pub(super) fn found<T>(answer: Result<T, Problem>) -> Option<Option<T>> {
    match answer {
        Err(Problem::Stopped) => None,
        answer => Some(answer.ok()),
    }
}

impl Plan {
    /// What to buy, worked out by simulating the fights, with what is usually brought.
    pub fn advise(db: &Db, book: &Book, question: &ItemQuestion, effort: &Effort) -> Plan {
        let usual = usual(db, book, question);
        usual.clone().bought(db, book, effort).unwrap_or(usual)
    }

    /// The next step; None when it was called off (`Effort::stop`).
    pub fn further(self, db: &Db, book: &Book, effort: &Effort) -> Option<Plan> {
        match self {
            plan if plan.settled => plan.explained(db, book, effort),
            plan if plan.equipped => plan.bought(db, book, effort),
            // There is a whole recommendation on screen: its runes do not change without its items.
            plan if plan.is_reopened() => plan.brought(book, effort)?.bought(db, book, effort),
            plan => plan.brought(book, effort),
        }
    }

    /// This recommendation, before anything of it is worked out, with what an earlier one about the
    /// same champion chose to bring: closer to what will come out than what is usual.
    pub fn after(self, earlier: Option<&Plan>) -> Plan {
        let Some(Plan { perks, skills, .. }) = earlier.cloned() else { return self };
        Plan { perks, skills, ..self }
    }

    /// This recommendation as it is, because the next step failed. Items of another question are not
    /// told as those of this one.
    pub fn failed(self) -> Plan {
        let buy = self.buy.filter(|_| self.settled);
        Plan { buy, equipped: true, settled: true, reasoned: true, failed: true, ..self }
    }

    // For a champion without a sheet, what is usual is all there is to say.
    fn brought(self, book: &Book, effort: &Effort) -> Option<Plan> {
        let perks = self.perks.chosen(book, &self.question, effort)?;
        let skills = self.skills.chosen(book, &perks.on(&self.question), effort)?;
        Some(Plan { perks, skills, equipped: true, ..self })
    }

    fn bought(self, db: &Db, book: &Book, effort: &Effort) -> Option<Plan> {
        let question = &self.question;
        let asked = self.perks.on(question);
        // Before a match it was chosen with the page. The items go with what it finishes first.
        let skills = match question.me.ranks {
            Some(_) => self.skills.chosen(book, &asked, effort)?,
            None => self.skills,
        };
        let answer = found(try_advise(&book.sheets, &book.typical, &skills.on(asked).known(book), effort))?;
        let Some(answer) = answer else {
            return Some(Plan { equipped: true, settled: true, reasoned: true, skills, ..self });
        };
        let mut buy = answer.buy_now.buy;
        // Plain boots may be a stop of their own on the way: the screens show them as a part of the
        // pair they become.
        let order: Vec<u32> = answer.order.into_iter().filter(|&id| is_finished(db, id)).collect();
        // The starting item comes first in the basket, and is told apart.
        let opening = buy.first().copied().filter(|&id| is_start(db, id));
        if opening.is_some() {
            buy.remove(0);
        }
        Some(Plan {
            whole: whole(db, question, &order),
            order,
            start: opening.or(self.start),
            buy: Some(buy),
            // Not those of the table: nobody weighed them for this match.
            others: answer.runner_up.map(|(order, _)| order).into_iter().chain(answer.also).collect(),
            swapped: answer.swapped.map(|(_, new)| new),
            previous: Some(answer.previous.into()),
            equipped: true,
            settled: true,
            refused: answer.refused,
            why: Whys::default(),
            reasoned: false,
            failed: false,
            skills,
            perks: self.perks,
            question: self.question,
        })
    }
}
