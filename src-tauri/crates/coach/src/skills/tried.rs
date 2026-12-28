//! Which of the orders from here on real players have tried. The points already spent are not
//! discussed: what was tried is only asked for as far as it goes with them.

use std::collections::BTreeSet;

use super::orders::{Course, START};
use super::rules::{rank, Ranks, R};
use crate::tested::{Keys, FINISHED};

type Order = Vec<usize>;

/// Ranks a start can leave any ability with: only one with more is being finished.
pub(super) const STARTED: u8 = 2;

/// The places of the keys a number of the table stands for.
fn places(keys: u32) -> Order {
    let digits = keys.to_string();
    let digits = digits.chars().filter_map(|digit| digit.to_digit(10));
    digits
        .filter_map(|digit| (digit as usize).checked_sub(1))
        .collect()
}

/// Whether somebody with these ranks may be on the way to finish `first`, and then `second`: they
/// finished nothing else before, and are not further with another than with the next of the two.
fn goes_on([first, second]: [usize; 2], ranks: Ranks) -> bool {
    let done = |key: usize| rank(&ranks, key) >= FINISHED;
    let next = if done(first) { second } else { first };
    let mut others = (0..R).filter(|&key| key != next);
    others.all(|key| {
        let right = match done(key) {
            true => key == first,
            false => rank(&ranks, key) <= rank(&ranks, next).max(STARTED),
        };
        right || done(next)
    })
}

/// Those of `all` that `keep` lets through, or all of them where it lets none.
fn narrowed(all: Vec<&Order>, keep: impl Fn(&Order) -> bool) -> Vec<&Order> {
    let kept: Vec<&Order> = all.iter().copied().filter(|order| keep(order)).collect();
    if kept.is_empty() {
        all
    } else {
        kept
    }
}

impl Course {
    /// Those of `plain` that keep to what was tried. `None` where nothing that was tried goes on
    /// from the ranks there are, and any order will do.
    pub fn tried(&self, keys: &Keys, plain: &[Order]) -> Option<BTreeSet<Order>> {
        let pairs = keys
            .pairs
            .iter()
            .filter_map(|&pair| match places(pair)[..] {
                [first, second] => Some([first, second]),
                _ => None,
            });
        let pairs: Vec<[usize; 2]> = pairs.filter(|&pair| goes_on(pair, self.from)).collect();
        let paired = plain.iter().filter(|order| {
            let at = self.finished(order);
            let at = |key: usize| at.get(key).copied().unwrap_or(usize::MAX);
            let mut pairs = pairs.iter();
            pairs.any(|&[first, second]| {
                let mut others = (0..R).filter(|&key| key != first && key != second);
                at(first) <= at(second) && others.all(|key| at(second) <= at(key))
            })
        });
        let paired: Vec<&Order> = paired.collect();
        let starts = self.rest_of(&keys.starts);
        let begun = narrowed(paired, |order| {
            starts.iter().any(|start| order.starts_with(start))
        });
        let kept = match self.spread(&keys.starts) {
            true => narrowed(begun, |order| self.spreads(order)),
            false => begun,
        };
        (!kept.is_empty()).then(|| kept.into_iter().cloned().collect())
    }

    /// The step at which `order` finishes each basic ability, 0 for one that is.
    pub(super) fn finished(&self, order: &[usize]) -> [usize; R] {
        let mut ranks = self.from;
        let done = |ranks: &Ranks, key: usize| rank(ranks, key) >= FINISHED;
        let mut out = std::array::from_fn(|key| if done(&ranks, key) { 0 } else { usize::MAX });
        for (step, &key) in order.iter().enumerate() {
            ranks = self.after(ranks, step, key);
            if let Some(at) = out.get_mut(key).filter(|_| done(&ranks, key)) {
                *at = (*at).min(step + 1);
            }
        }
        out
    }

    /// The two basic abilities `order` finishes first and second, by their places.
    pub(super) fn first_two(&self, order: &[usize]) -> Option<[usize; 2]> {
        let at = self.finished(order);
        let step = |key: usize| at.get(key).copied().unwrap_or(usize::MAX);
        let mut keys: Vec<usize> = (0..R).filter(|&key| step(key) != usize::MAX).collect();
        keys.sort_by_key(|&key| step(key));
        match keys[..] {
            [first, second, ..] => Some([first, second]),
            _ => None,
        }
    }

    /// What is left of the first three points, for each way of spending them that begins with
    /// those already spent, in whatever order.
    fn rest_of(&self, starts: &[u32]) -> Vec<Order> {
        let left = self.start();
        let spent = START - left;
        let begun = |start: &Order| {
            let before = start.get(..spent).unwrap_or(start);
            let times = |key: usize| before.iter().filter(|&&one| one == key).count();
            let mut mine = self.rules.ordinary();
            mine.all(|key| times(key) == usize::from(rank(&self.from, key)))
        };
        let starts = starts.iter().map(|&start| places(start));
        let starts = starts.filter(|start| left > 0 && begun(start));
        starts
            .map(|start| start.into_iter().skip(spent).collect())
            .collect()
    }

    /// Whether this is somebody who gets a point in each basic ability by the fourth level, as nearly
    /// everybody does: not one who is seen to put the first three in the same.
    fn spread(&self, starts: &[u32]) -> bool {
        let mine = self.rules.ordinary();
        let mut starts = starts.iter().map(|&start| places(start));
        !starts.any(|start| {
            let basic: BTreeSet<&usize> = start.iter().filter(|&&key| key < R).collect();
            basic.len() < 2 && start.iter().all(|key| mine.contains(key))
        })
    }

    /// Whether, once the start is over, a basic ability without a point goes before the others.
    fn spreads(&self, order: &[usize]) -> bool {
        let mut ranks = self.from;
        let mut steps = order.iter().enumerate();
        steps.all(|(step, &key)| {
            let missing = |key: usize| key < R && rank(&ranks, key) == 0;
            // An ultimate that is due is alone in the list.
            let choice = self.open(ranks, step).into_iter().any(missing);
            let right = step < self.start() || !choice || missing(key);
            ranks = self.after(ranks, step, key);
            right
        })
    }
}
