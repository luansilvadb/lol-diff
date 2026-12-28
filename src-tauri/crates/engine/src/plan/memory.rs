//! What a running match leaves for its next question: when each item was first seen, my last
//! purchase and the last recommendation, so that the next one changes only for a reason. It goes
//! with the match: another one starts from nothing.

use std::collections::HashMap;

use super::answer::Plan;
use super::bags::Bags;
use super::book::Book;
use super::question::{ItemQuestion, SeenItem};
use super::shelf::{held, is_boots, is_free_pair};
use crate::screens::MatchRequest;
use crate::Db;

// A clock this far back is another match with the same ten.
const BACK_MINUTES: f64 = 1.0;
// Whoever starts to look later than this cannot tell when an item was bought.
const FROM_THE_START: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Side {
    Me,
    Ally,
    Enemy,
}

type Seat = (Side, String);

#[derive(Default)]
pub struct MatchMemory {
    roster: Vec<Seat>,
    minute: f64,
    items: HashMap<Seat, Vec<SeenItem>>,
    last_purchase: Option<f64>,
    latest: Option<MatchRequest>,
    last: Option<Plan>,
    bags: Bags,
    // The answer to the latest question, when the engine failed at it.
    failure: Option<Plan>,
}

fn roster(request: &MatchRequest) -> Vec<Seat> {
    let seat = |side, champion: &Option<String>| (side, champion.clone().unwrap_or_default());
    let allies = request.allies.iter().filter(|ally| ally.name != request.me.name);
    let enemies = request.enemies.iter().map(|enemy| seat(Side::Enemy, &enemy.champion_id));
    // The game may list the same ten in another order.
    let mut others: Vec<Seat> = allies.map(|ally| seat(Side::Ally, &ally.champion_id)).chain(enemies).collect();
    others.sort_by(|a, b| (a.0 as u8, &a.1).cmp(&(b.0 as u8, &b.1)));
    std::iter::once(seat(Side::Me, &request.me.champion_id)).chain(others).collect()
}

impl MatchMemory {
    /// Whether this is the match remembered.
    pub fn is_of(&self, request: &MatchRequest) -> bool {
        self.roster == roster(request) && request.minute > self.minute - BACK_MINUTES
    }

    /// Takes in what the request shows of the match. One older than the last is of no news.
    pub fn follow(&mut self, db: &Db, book: &Book, request: &MatchRequest) {
        if !self.is_of(request) {
            *self = MatchMemory { roster: roster(request), ..MatchMemory::default() };
        }
        let first = self.items.is_empty();
        if request.minute < self.minute {
            return;
        }
        self.minute = request.minute;
        self.latest = Some(request.clone());
        let me = &request.me;
        let usual = self.boots(db, book, request);
        let mine = held(db, book, &me.items, me.hidden_boots.as_ref(), usual);
        let new = self.see(Side::Me, &me.champion_id, mine, first);
        let bought = new.iter().any(|&id| !is_free_pair(id, &me.items, me.hidden_boots.as_ref()));
        if bought && !first {
            self.last_purchase = Some(request.minute);
        }
        for ally in request.allies.iter().filter(|ally| ally.name != me.name) {
            self.see(Side::Ally, &ally.champion_id, held(db, book, &ally.items, None, None), first);
        }
        for enemy in &request.enemies {
            self.see(Side::Enemy, &enemy.champion_id, held(db, book, &enemy.items, None, None), first);
        }
    }

    // The pair somebody finished out of sight is taken for the one recommended.
    fn boots(&self, db: &Db, book: &Book, request: &MatchRequest) -> Option<u32> {
        let usual = || book.usual(request.me.champion_id.as_deref()?, request.my_role(db).as_deref());
        let order = self.last.as_ref().map(|plan| plan.whole.clone()).or_else(|| usual().map(|build| build.order.clone()));
        order?.into_iter().find(|&id| is_boots(db, id))
    }

    // Answers what is there that was not.
    fn see(&mut self, side: Side, champion: &Option<String>, now: Vec<u32>, first: bool) -> Vec<u32> {
        let kept = self.items.entry((side, champion.clone().unwrap_or_default())).or_default();
        let mut before = std::mem::take(kept);
        let since = (!first || self.minute <= FROM_THE_START).then_some(self.minute);
        let mut new = Vec::new();
        *kept = now
            .into_iter()
            .map(|id| match before.iter().position(|item| item.id == id) {
                Some(at) => before.swap_remove(at),
                None => {
                    new.push(id);
                    SeenItem { id, since }
                }
            })
            .collect();
        new
    }

    pub(super) fn items(&self, side: Side, champion: &Option<String>) -> Vec<SeenItem> {
        self.items.get(&(side, champion.clone().unwrap_or_default())).cloned().unwrap_or_default()
    }

    pub(super) fn last_purchase(&self) -> Option<f64> {
        self.last_purchase
    }

    /// The last recommendation worked out for this match.
    pub fn last(&self) -> Option<&Plan> {
        self.last.as_ref()
    }

    /// What `question` goes on from: what was told when the bag was as it is, or else the last.
    pub fn before(&self, question: &ItemQuestion) -> Option<&Plan> {
        self.bags.of(question).or(self.last.as_ref())
    }

    /// The newest that was asked about it.
    pub fn latest(&self) -> Option<&MatchRequest> {
        self.latest.as_ref()
    }

    /// What there is to say of the latest question, when the engine failed before it got to the items.
    pub fn failure(&self) -> Option<&Plan> {
        self.failure.as_ref()
    }

    /// What failed is tried again.
    pub fn retry(&mut self) {
        self.failure = None;
        if let Some(last) = self.last.as_mut().filter(|last| last.failed) {
            (last.failed, last.reasoned) = (false, false);
        }
    }

    /// A failure takes the place of no recommendation: the next one goes on from that.
    pub fn remember(&mut self, db: &Db, mut plan: Plan) {
        if plan.failed && plan.is_generic() {
            self.failure = Some(plan);
            return;
        }
        if let Some(earlier) = self.before(&plan.question) {
            plan.follow(db, earlier);
        }
        self.bags.keep(&plan);
        self.last = Some(plan);
    }
}
