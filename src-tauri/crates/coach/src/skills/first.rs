//! The basic ability that is finished before the others: whoever goes for one builds for it.

use super::orders::Course;
use super::rules::{place, rank, Ranks, R};
use super::tried::STARTED;
use crate::tested::{Allowed, FINISHED};

/// The one `order` finishes first, a letter a level.
pub(crate) fn finished_first(order: &str) -> Option<usize> {
    let mut ranks = [0; R];
    order.chars().filter_map(place).find(|&key| {
        let rank = ranks.get_mut(key);
        rank.is_some_and(|rank| {
            *rank += 1;
            *rank == FINISHED
        })
    })
}

/// The one that whoever spent their points like this goes for. `None` while the start is not over,
/// and once two are finished: which was the first is not seen any more.
pub(crate) fn going_for(ranks: Ranks) -> Option<usize> {
    let most = (0..R).map(|key| rank(&ranks, key).min(FINISHED)).max()?;
    let mut furthest = (0..R).filter(|&key| rank(&ranks, key) >= most);
    let one = furthest.next().filter(|_| most > STARTED)?;
    furthest.next().is_none().then_some(one)
}

impl Course {
    /// Those of `orders` whose first ability goes with the rest: with what was chosen before them and
    /// with `items`, leaving a whole build. Whatever cannot be had is let go, the items first.
    pub fn going(
        &self,
        orders: Vec<Vec<usize>>,
        allowed: &Allowed,
        items: &[u32],
    ) -> Vec<Vec<usize>> {
        let ways: [&dyn Fn(usize) -> bool; 3] = [
            &|key| allowed.finishes(key, items) && allowed.leaves_a_build(key),
            &|key| allowed.finishes(key, items),
            &|key| allowed.finishes(key, &[]),
        ];
        let goes = |order: &Vec<usize>, way: &dyn Fn(usize) -> bool| {
            let at = self.finished(order).into_iter().enumerate();
            let done = at.filter(|&(_, at)| at < usize::MAX);
            done.min_by_key(|&(_, at)| at)
                .is_none_or(|(key, _)| way(key))
        };
        let way = ways
            .into_iter()
            .find(|way| orders.iter().any(|order| goes(order, way)));
        let Some(way) = way else {
            return orders;
        };
        orders
            .into_iter()
            .filter(|order| goes(order, way))
            .collect()
    }
}
