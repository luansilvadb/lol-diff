//! What is recommended: what the champion usually buys, the last recommendation brought up to
//! date, or a new one, worked out for this very match.

use coach::{advise_with, Effort};

use super::book::Book;
use super::question::{ItemQuestion, LastPlan};
use super::shelf::{is_boots, is_finished, is_start};
use super::why::Why;
use crate::Db;

/// Places for finished items, boots among them. The lane quest of the bottom lane keeps its boots apart.
const PLACES: usize = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub question: ItemQuestion,
    /// What is still to be completed, in order, boots included.
    pub order: Vec<u32>,
    /// The order with what was already held when it was made, as the player is told it.
    pub whole: Vec<u32>,
    /// What to walk out of base with at the very start.
    pub start: Option<u32>,
    /// What to buy with the gold of the question, nothing being worth it yet when empty. None when
    /// nobody worked it out.
    pub buy: Option<Vec<u32>>,
    /// Orders about as good, the closest first.
    pub others: Vec<Vec<u32>>,
    /// To be handed back with the next question of the match.
    pub previous: Option<LastPlan>,
    /// Worked out for the question, and not only the usual or the last one.
    pub settled: bool,
    /// Fights the simulator refused.
    pub refused: usize,
    /// What each item is there for. Until `reasoned`, as told last time in the same match.
    pub why: Why,
    pub reasoned: bool,
}

fn done(db: &Db, question: &ItemQuestion) -> Vec<u32> {
    question.held().filter(|&id| is_finished(db, id)).collect()
}

fn whole(db: &Db, question: &ItemQuestion, order: &[u32]) -> Vec<u32> {
    done(db, question).into_iter().chain(order.iter().copied()).collect()
}

/// `order` without what is held, and no longer than there is room for.
fn pending(db: &Db, question: &ItemQuestion, order: &[u32]) -> Vec<u32> {
    let done = done(db, question);
    let shod = done.iter().any(|&id| is_boots(db, id));
    let left = order.iter().copied().filter(|&id| !done.contains(&id) && !(shod && is_boots(db, id)));
    let places = PLACES + usize::from(question.me.role.as_deref() == Some("BOTTOM"));
    left.take(places.saturating_sub(done.len())).collect()
}

/// What the champion usually buys: there at once, for any question.
pub fn usual(db: &Db, book: &Book, question: &ItemQuestion) -> Plan {
    let me = &question.me;
    let build = me.champion.as_deref().and_then(|id| book.usual(id, me.role.as_deref()));
    let Some(build) = build else { return Plan { question: question.clone(), ..Plan::default() } };
    let order = pending(db, question, &build.order);
    Plan {
        whole: whole(db, question, &order),
        order,
        start: build.start.first().copied(),
        others: build.ties.iter().map(|tied| tied.order.clone()).collect(),
        question: question.clone(),
        ..Plan::default()
    }
}

impl Plan {
    /// Worked out by simulating the fights. For a champion without a sheet, what is usual is all
    /// there is to say.
    pub fn advise(db: &Db, book: &Book, question: &ItemQuestion, effort: &Effort) -> Plan {
        let usual = usual(db, book, question);
        let Some(answer) = advise_with(&book.sheets, &book.typical, &question.known(book), effort) else {
            return Plan { settled: true, reasoned: true, ..usual };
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
        let ties = usual.others.into_iter().chain([usual.whole]);
        Plan {
            whole: whole(db, question, &order),
            order,
            start: opening.or(usual.start),
            buy: Some(buy),
            others: answer.runner_up.map(|(order, _)| order).into_iter().chain(ties).collect(),
            previous: Some(answer.previous.into()),
            settled: true,
            refused: answer.refused,
            question: question.clone(),
            why: Why::default(),
            reasoned: false,
        }
    }

    /// Whether this is an answer to `question` too, asked about the same match: nothing but a
    /// little time and gold went by. An older question is answered as well.
    pub fn answers(&self, question: &ItemQuestion) -> bool {
        const MINUTES: f64 = 0.75;
        const GOLD: f64 = 50.0;
        let asked = &self.question;
        if !self.settled || asked.minute > question.minute {
            return self.settled;
        }
        let gold = question.gold.unwrap_or_default() - asked.gold.unwrap_or_default();
        let soon = question.minute - asked.minute < MINUTES && (0.0..GOLD).contains(&gold);
        let rest = |of: &ItemQuestion| ItemQuestion { minute: 0.0, gold: None, previous: None, ..of.clone() };
        soon && rest(asked) == rest(question)
    }

    /// Takes over what `last`, of the same match, knew of the items. It still holds when neither the
    /// recommendation nor what the enemies finished has changed.
    pub(super) fn follow(&mut self, db: &Db, last: &Plan) {
        if self.others.len() <= 1 {
            // A recommendation that was kept looked for no other.
            self.others = last.others.clone();
        }
        if self.reasoned {
            return;
        }
        let finished = |plan: &Plan| {
            let items = plan.question.enemies.iter().flat_map(|seat| seat.items.iter().flatten());
            items.filter(|item| is_finished(db, item.id)).count()
        };
        self.why = last.why.clone();
        self.reasoned = last.reasoned && self.whole == last.whole && finished(self) == finished(last);
    }

    /// This recommendation in a later moment of its match, before a new one is there.
    pub fn carried(&self, db: &Db, question: &ItemQuestion) -> Plan {
        let order = pending(db, question, &self.order);
        let same = question.me.items == self.question.me.items && question.gold >= self.question.gold;
        Plan {
            whole: whole(db, question, &order),
            order,
            buy: self.buy.clone().filter(|_| same),
            question: question.clone(),
            settled: false,
            ..self.clone()
        }
    }

    /// Items worth a thought instead of one of the order: those of the orders about as good.
    pub(super) fn alternatives(&self, db: &Db) -> Vec<u32> {
        const SHOWN: usize = 5;
        let mut out: Vec<u32> = Vec::new();
        for &id in self.others.iter().flatten() {
            if !self.whole.contains(&id) && !out.contains(&id) && !is_boots(db, id) && is_finished(db, id) {
                out.push(id);
            }
        }
        out.truncate(SHOWN);
        out
    }
}
