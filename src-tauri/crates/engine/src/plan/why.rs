//! What each item is there for, as `coach` finds out by the same fights: in which of them it works,
//! against whom, by its numbers or by an effect, and what would take its place.

use coach::{why_all, Effort, Problem, Why};

use super::answer::Plan;
use super::book::Book;
use super::reasons::{leaning, reasons, Team};
use crate::{Db, TextKey};

/// Of the items of an order and of those about as good, each with its reasons in words, the one
/// that weighs most first; and those of the order that only a longer match than usual gets to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Whys(Vec<(Why, Vec<TextKey>)>, Vec<u32>);

impl Whys {
    pub fn of(&self, id: u32) -> &[TextKey] {
        self.0.iter().find(|(why, _)| why.item == id).map_or(&[], |(_, reasons)| reasons)
    }

    /// The numbers behind them, of those `items` there is something to say of: of one that only a
    /// long match gets to, that alone.
    pub fn numbers(&self, items: &[u32]) -> Vec<Why> {
        let of = |id: &u32| self.0.iter().find(|(why, _)| why.item == *id).map(|(why, _)| why.clone());
        let late = |id: &u32| self.1.contains(id).then(|| Why { item: *id, long: true, ..Why::default() });
        items.iter().filter_map(|id| of(id).or_else(|| late(id))).collect()
    }
}

impl Plan {
    /// Finds out what each item of the order, and of those about as good, is there for. None when
    /// it was called off.
    pub fn explained(self, db: &Db, book: &Book, effort: &Effort) -> Option<Plan> {
        let known = self.asked().known(book);
        // What comes only in a long match is looked at when its "?" is opened.
        let effort = &Effort { ordinary: true, ..effort.clone() };
        let ask = |order: &[u32], items: &[u32]| match why_all(&book.sheets, &book.typical, &known, order, items, effort) {
            Err(Problem::Stopped) => None,
            found => Some(found.unwrap_or_default()),
        };
        let mut all = ask(&self.order, &self.order)?;
        // With something told of the order, what is not is past the end of an ordinary match.
        let told = |id: &u32| all.iter().any(|why| why.item == *id);
        let beyond = self.order.iter().copied().filter(|id| !all.is_empty() && !told(id)).collect();
        // Each of the others is told in the first order that has it.
        let mut left = self.alternatives(db);
        for order in &self.others {
            let (here, rest): (Vec<u32>, Vec<u32>) = left.into_iter().partition(|id| order.contains(id));
            left = rest;
            if !here.is_empty() {
                all.extend(ask(order, &here)?);
            }
        }
        let team = Team::of(db, &self.question);
        let leaning = leaning(&all);
        let told = all.into_iter().map(|why| {
            let mut reasons = reasons(&team, book, &leaning, &why);
            // Why they are there comes before what they do: the player was told of others.
            if self.swapped == Some(why.item) {
                reasons.insert(0, TextKey::new("build.why.swapped"));
            }
            (why, reasons)
        });
        Some(Plan { why: Whys(told.collect(), beyond), reasoned: true, ..self })
    }
}
