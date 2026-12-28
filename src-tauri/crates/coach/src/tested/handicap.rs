//! What each choice has to be ahead by for being rarer than the most made one in its place. What
//! is new, what a part in the bag asks for, what answers the enemies (`answers.rs`) and what nothing
//! was counted of has nothing to prove.

use std::collections::BTreeSet;

use advisor::{handicap, item_handicap, Handicap, Kind};

use super::outset;
use super::usage::{told, Shares, Usage};
use super::Allowed;

#[cfg(test)]
mod tests;

/// The share of the most made one.
fn most(shares: &Shares) -> f64 {
    f64::from(shares.values().copied().max().unwrap_or(0))
}

/// The share of each of `ids`, where there is one for each.
fn listed(ids: &[u32], shares: &[u32]) -> Shares {
    let all = ids.iter().copied().zip(shares.iter().copied());
    let whole = ids.len() == shares.len();
    all.filter(|_| whole).collect()
}

impl<'a> Allowed<'a> {
    fn part<T: ?Sized>(
        &self,
        get: impl Fn(&'a Usage) -> &'a T,
        empty: impl Fn(&T) -> bool,
    ) -> Option<&'a T> {
        told(self.usage, self.lane, get, empty)
    }

    fn shares(&self, get: impl Fn(&'a Usage) -> &'a Shares) -> Shares {
        let found = self.part(get, Shares::is_empty);
        found.cloned().unwrap_or_default()
    }

    /// The share of something nobody lists: less than what it takes to be listed.
    fn least(&self) -> f64 {
        let percent = self.known.map_or(0.0, |(table, _)| table.enough.percent);
        percent * 10.0
    }

    fn share(&self, shares: &Shares, id: u32) -> f64 {
        let share = shares.get(&id).map_or(0.0, |&share| f64::from(share));
        share.max(self.least())
    }

    fn among(&self, shares: &Shares, id: u32) -> f64 {
        handicap(most(shares), self.share(shares, id))
    }

    /// What those of `ids`, items or boots, cost among `shares`.
    fn costs(
        &self,
        shares: &Shares,
        ids: impl Iterator<Item = u32>,
    ) -> impl Iterator<Item = (u32, f64)> {
        let free = |id: u32| {
            let new = self.known.is_some_and(|(table, _)| table.new.contains(&id));
            let sheet = self.book.items.iter().find(|sheet| sheet.id == id);
            let answers = sheet.is_some_and(|sheet| self.threats.answers(sheet));
            new || self.begun.contains(&id) || answers
        };
        let all = ids.filter(move |&id| !free(id));
        let cost = |id: u32| (id, item_handicap(most(shares), self.share(shares, id)));
        let costs: Vec<(u32, f64)> = all.map(cost).collect();
        costs.into_iter()
    }

    /// Every item and pair of boots that answers what the enemies have.
    fn answering(&self) -> BTreeSet<u32> {
        let all = self.book.items.iter();
        let answering = all.filter(|sheet| self.threats.answers(sheet));
        answering.map(|sheet| sheet.id).collect()
    }

    /// Of items and boots, for whoever plans a path.
    pub(crate) fn handicap(&self) -> Handicap {
        let Some((_, tried)) = self.known else {
            return Handicap::default();
        };
        let lists = |get: fn(&Usage) -> &Vec<u32>, ids: &[u32]| {
            let found = self.part(get, Vec::is_empty);
            found.map_or_else(Shares::new, |shares| listed(ids, shares))
        };
        let shares = [
            lists(|usage| &usage.first, &tried.first),
            lists(|usage| &usage.second, &tried.second),
            lists(|usage| &usage.items, &tried.items),
        ];
        let own = self.made.iter();
        let own = own.filter_map(|made| self.choices?.own.get(made)).flatten();
        let items: Vec<u32> = tried.items.iter().chain(own).copied().collect();
        let boots = self.shares(|usage| &usage.boots);
        let worn: Vec<u32> = boots.keys().copied().collect();
        Handicap {
            places: shares.map(|shares| self.costs(&shares, items.iter().copied()).collect()),
            boots: self.costs(&boots, worn.into_iter()).collect(),
            answers: self.answering(),
        }
    }

    /// Of what a match begins with, among those of its kind.
    pub(crate) fn start_cost(&self, id: u32) -> f64 {
        let kind = |id: u32| self.book.catalog.get(id).map(|item| item.kind);
        let mine = kind(id);
        if !matches!(mine, Some(Kind::Starter | Kind::Jungle)) {
            return 0.0;
        }
        let mut shares = self.shares(|usage| &usage.begins);
        shares.retain(|&other, _| kind(other) == mine);
        self.among(&shares, id)
    }

    pub(crate) fn keystone_cost(&self, id: u32) -> f64 {
        self.among(&self.shares(|usage| &usage.keystones), id)
    }

    /// Of two spells, against the two that are taken most.
    pub(crate) fn spells_cost(&self, pair: &[u32]) -> f64 {
        let shares = self.shares(|usage| &usage.spells);
        let mut most: Vec<u32> = shares.values().copied().collect();
        most.sort_unstable_by(|a, b| b.cmp(a));
        let mut mine: Vec<f64> = pair.iter().map(|&id| self.share(&shares, id)).collect();
        mine.sort_by(|a, b| b.total_cmp(a));
        let each = most.into_iter().zip(mine);
        each.map(|(most, mine)| handicap(f64::from(most), mine))
            .sum()
    }

    pub(crate) fn shards_cost(&self, three: &[u32]) -> f64 {
        let Ok(three) = <[u32; 3]>::try_from(three) else {
            return 0.0;
        };
        self.among(&self.shares(|usage| &usage.shards), outset::code(three))
    }

    /// Of finishing these two abilities first and second, by their places from 0.
    pub(crate) fn abilities_cost(&self, [first, second]: [usize; 2]) -> f64 {
        let pair = (first as u32 + 1) * 10 + second as u32 + 1;
        self.among(&self.shares(|usage| &usage.pairs), pair)
    }
}
