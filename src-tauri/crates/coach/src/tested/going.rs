//! Whether things that were each tried go together too: the items of a build, its boots, the
//! keystone and the basic ability finished before the others.

use advisor::{Apart, Kind};

use super::choices::{first_ability, keystone};
use super::mixed::WHOLE;
use super::Allowed;

impl<'a> Allowed<'a> {
    /// The same to whoever brings the keystone of a `page` and finishes the ability in the place `best` before the
    /// others. Where nobody does both, the build goes by the keystone.
    pub fn choosing(mut self, page: Option<u32>, best: Option<usize>) -> Allowed<'a> {
        self.made = page.map(keystone).into_iter().collect();
        let ability = best.map(first_ability).filter(|&id| self.chosen(id));
        self.made.extend(ability);
        self
    }

    /// Whether `id` goes with what was chosen besides items.
    fn chosen(&self, id: u32) -> bool {
        let choices = self.choices;
        choices.is_none_or(|choices| choices.apart.goes(id, &self.made))
    }

    /// Whether whoever made one of the same choices tried it, too few to count for the lane.
    pub(super) fn own(&self, id: u32) -> bool {
        let lists = self.choices.map(|choices| &choices.own);
        let mut mine = self.made.iter().filter_map(|made| lists?.get(made));
        mine.any(|items| items.contains(&id))
    }

    /// Whether whoever builds `id` leaves out neither any of `others` nor what was chosen.
    pub(super) fn goes(&self, id: u32, others: &[u32]) -> bool {
        let known = self.known;
        self.chosen(id) && known.is_none_or(|(_, tried)| tried.apart.goes(id, others))
    }

    /// Whether whoever made these choices builds each of `order`.
    pub fn suits(&self, order: &[u32]) -> bool {
        order.iter().all(|&id| self.chosen(id))
    }

    /// Whether the ability in the place `best` is finished first by whoever made these choices and
    /// builds `items`.
    pub fn finishes(&self, best: usize, items: &[u32]) -> bool {
        let ability = first_ability(best);
        let choices = self.choices;
        self.chosen(ability) && choices.is_none_or(|choices| choices.apart.goes(ability, items))
    }

    /// Whether finishing it first leaves a whole build to choose from. Two choices may go together
    /// and have next to no item in common.
    pub fn leaves_a_build(&self, best: usize) -> bool {
        let (Some((_, tried)), Some(choices)) = (self.known, self.choices) else {
            return true;
        };
        let ability = first_ability(best);
        let own = self.made.iter().chain([&ability]);
        let own = own.filter_map(|made| choices.own.get(made)).flatten();
        let goes = |id: &&u32| self.chosen(**id) && choices.apart.goes(**id, &[ability]);
        let there = |ids: &[u32]| ids.iter().any(|id| goes(&id));
        let count = tried.items.iter().chain(own).filter(goes).count();
        count >= WHOLE && [&tried.first, &tried.second].iter().all(|ids| there(ids))
    }

    /// The pairs to keep out of a build, those of what was chosen among them.
    pub(super) fn apart(&self) -> Apart {
        let known = self.known.map(|(_, tried)| tried.apart.clone());
        let mut all = known.unwrap_or_default();
        let choices = self.choices.iter().flat_map(|choices| &choices.apart.0);
        all.0
            .extend(choices.filter(|(_, choice)| self.made.contains(choice)));
        all
    }

    fn finished(&self, id: u32) -> bool {
        let item = self.book.catalog.get(id);
        item.is_some_and(|item| item.kind == Kind::Finished)
    }

    /// Whether everything in `order`, bought from the start of a match on, was tried where it is
    /// and with the rest.
    pub fn order(&self, order: &[u32]) -> bool {
        let places = self.places(order);
        let items = order.iter().copied().filter(|&id| self.finished(id));
        let mut items = items.enumerate();
        order
            .iter()
            .all(|&id| self.item(id) && self.goes(id, order))
            && items.all(|(at, id)| places.takes(at, id, |_| true))
    }

    /// Whether `id` could be in `order`, everything a build is made of, in the place of `item`.
    pub fn instead(&self, order: &[u32], item: u32, id: u32) -> bool {
        let before = order.iter().take_while(|&&other| other != item);
        let place = before.filter(|&&other| self.finished(other)).count();
        let rest = order.iter().copied().filter(|&other| other != item);
        let rest: Vec<u32> = rest.collect();
        let placed = || self.places(&[id]).takes(place, id, |_| true);
        self.item(id) && self.goes(id, &rest) && (!self.finished(id) || placed())
    }
}
