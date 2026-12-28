//! What each item is there for, as `coach` finds out by the same fights: in which of them it works,
//! against whom, by its numbers or by an effect, and what would take its place.

use coach::{why_beside, Effort, Of, Problem, Why};

use super::answer::Plan;
use super::book::Book;
use super::reasons::{leaning, reasons, Team, SHOWN};
use crate::{Db, TextKey};

/// Of the items of an order and of those about as good, each with its reasons in words, the one
/// that weighs most first; those of the order that only a longer match than usual gets to; and
/// what is said of swapped boots there is nothing else to say of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Whys(Vec<(Why, Vec<TextKey>)>, Vec<u32>, Option<(u32, [TextKey; 1])>);

impl Whys {
    pub fn of(&self, id: u32) -> &[TextKey] {
        let told = self.0.iter().find(|(why, _)| why.item == id).map(|(_, reasons)| reasons.as_slice());
        let swapped = self.2.iter().find(|(item, _)| *item == id).map(|(_, reason)| reason.as_slice());
        told.or(swapped).unwrap_or(&[])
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
        // Each of the others is told in the first order that has it.
        let mut left = self.alternatives(db);
        let mut orders: Vec<(&[u32], Vec<u32>)> = vec![(&self.order, self.order.clone())];
        for order in &self.others {
            let (here, rest): (Vec<u32>, Vec<u32>) = left.into_iter().partition(|id| order.contains(id));
            left = rest;
            if !here.is_empty() {
                orders.push((order, here));
            }
        }
        let orders: Vec<Of> = orders.iter().map(|(order, here)| (*order, here.as_slice())).collect();
        let all = match why_beside(&book.sheets, &book.typical, &known, &orders, effort) {
            Err(Problem::Stopped) => return None,
            found => found.unwrap_or_default(),
        };
        // With something told of the order, what is not is past the end of an ordinary match.
        let told = |id: &u32| all.iter().any(|why| why.item == *id);
        let some = self.order.iter().any(told);
        let beyond = self.order.iter().copied().filter(|id| some && !told(id)).collect();
        let team = Team::of(db, &self.question);
        let leaning = leaning(&all);
        let swapped = || TextKey::new("build.why.swapped");
        let told = all.into_iter().map(|why| {
            let mut reasons = reasons(&team, book, &leaning, &why);
            // Why they are there comes before what they do: the player was told of others.
            if self.swapped == Some(why.item) {
                reasons.insert(0, swapped());
                reasons.truncate(SHOWN);
            }
            (why, reasons)
        });
        let told: Vec<(Why, Vec<TextKey>)> = told.collect();
        // Boots left for last are past what an ordinary match gets to, and are swapped all the same.
        let alone = self.swapped.filter(|&id| !told.iter().any(|(why, _)| why.item == id));
        let why = Whys(told, beyond, alone.map(|id| (id, [swapped()])));
        Some(Plan { why, reasoned: true, ..self })
    }
}
