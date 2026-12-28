//! What is recommended: what the champion usually brings and buys, the last recommendation brought
//! up to date, or a new one, worked out for this very match.

use super::book::Book;
use super::perks::{usual_perks, Perks};
use super::question::{ItemQuestion, LastPlan};
use super::shelf::{is_boots, is_finished, waits_for_boots};
use super::skills::{usual_skills, Skills};
use super::why::Whys;
use crate::Db;

/// Places for finished items, boots among them. The lane quest of the bottom lane keeps its boots apart.
const PLACES: usize = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub question: ItemQuestion,
    pub perks: Perks,
    pub skills: Skills,
    /// Whether `perks` are those of the question. In a match they always are: what was brought was
    /// brought.
    pub equipped: bool,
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
    /// Boots that took the place of others, the rest of the order standing.
    pub swapped: Option<u32>,
    /// To be handed back with the next question of the match.
    pub previous: Option<LastPlan>,
    /// Worked out for the question, and not only the usual or the last one.
    pub settled: bool,
    /// Fights the simulator refused.
    pub refused: usize,
    /// What each item is there for. Until `reasoned`, as told last time in the same match.
    pub why: Whys,
    pub reasoned: bool,
    /// The engine failed at a step of it, so this is all there is to say of the question for now.
    pub failed: bool,
}

fn done(db: &Db, question: &ItemQuestion) -> Vec<u32> {
    question.held().filter(|&id| is_finished(db, id)).collect()
}

pub(super) fn whole(db: &Db, question: &ItemQuestion, order: &[u32]) -> Vec<u32> {
    done(db, question).into_iter().chain(order.iter().copied()).collect()
}

/// `order` without what is held, and no longer than there is room for.
pub(super) fn pending(db: &Db, question: &ItemQuestion, order: &[u32]) -> Vec<u32> {
    let done = done(db, question);
    let shod = done.iter().any(|&id| is_boots(db, id));
    let left = order.iter().copied().filter(|&id| !done.contains(&id) && !(shod && is_boots(db, id)));
    let mut left: Vec<u32> = left.collect();
    let waits = db.book().is_some_and(|book| waits_for_boots(db, book, &question.me, question.minute));
    // Boots that are not sold yet are not what to go for next.
    if let Some(at) = left.iter().position(|&id| !is_boots(db, id)).filter(|_| waits) {
        left[..=at].rotate_right(1);
    }
    let places = PLACES + usize::from(question.me.role.as_deref() == Some("BOTTOM"));
    left.truncate(places.saturating_sub(done.len()));
    left
}

/// What the champion usually brings and buys: there at once, for any question.
pub fn usual(db: &Db, book: &Book, question: &ItemQuestion) -> Plan {
    let me = &question.me;
    let (perks, skills) = (usual_perks(book, question), usual_skills(book, question));
    let plan = Plan { question: question.clone(), perks, skills, ..Plan::default() };
    let build = me.champion.as_deref().and_then(|id| book.usual(id, me.role.as_deref()));
    let Some(build) = build else { return plan };
    let order = pending(db, question, &build.order);
    Plan {
        whole: whole(db, question, &order),
        order,
        start: build.start.first().copied(),
        others: build.ties.iter().map(|tied| tied.order.clone()).collect(),
        ..plan
    }
}

/// What there is to say in a running match before anything of it is worked out: who usually brings
/// what. What the champion usually buys goes with what it usually brings, which may not be what was
/// brought here, so no item is told.
pub fn unweighed(db: &Db, book: &Book, question: &ItemQuestion) -> Plan {
    let usual = usual(db, book, question);
    Plan { order: Vec::new(), whole: Vec::new(), others: Vec::new(), equipped: true, ..usual }
}

impl Plan {
    /// Whether there is nothing more to come and still nobody worked out what to buy: the engine
    /// failed before it got there, or no sheet describes the champion.
    pub fn is_generic(&self) -> bool {
        self.settled && self.buy.is_none()
    }

    /// The question with what is assumed to be brought and ranked up: asked again, it needs nothing
    /// else.
    pub fn asked(&self) -> ItemQuestion {
        self.skills.on(self.perks.on(&self.question))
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
        if self.others.is_empty() {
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
        Plan {
            whole: whole(db, question, &order),
            order,
            buy: self.left_to_buy(question),
            question: question.clone(),
            settled: false,
            ..self.clone()
        }
    }

    // The list without what was bought of it. Nothing is known of what the gold still covers once
    // it went into anything else.
    fn left_to_buy(&self, question: &ItemQuestion) -> Option<Vec<u32>> {
        let take = |from: &mut Vec<u32>, id: u32| from.iter().position(|&other| other == id).map(|at| from.swap_remove(at));
        let mut before: Vec<u32> = self.question.held().collect();
        let new: Vec<u32> = question.held().filter(|&id| take(&mut before, id).is_none()).collect();
        let mut left = self.buy.clone()?;
        let listed = new.iter().all(|&id| left.iter().position(|&other| other == id).map(|at| left.remove(at)).is_some());
        (listed && (!new.is_empty() || question.gold >= self.question.gold)).then_some(left)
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
