//! What a champion buys when it always takes the item that gives it most for its price, on top of
//! what it already has, against the lanes' casts. The planner of `advisor` does better, but ten
//! times as slowly: to know what the others will be holding, this is enough.

use std::cell::RefCell;
use std::collections::BTreeMap;

use advisor::economy::growth::units_after;
use advisor::{scene_weights, Apart, Handicap, Held, HeldItem, Kind, Places, Situation};

use crate::advise::Question;
use crate::judge::MatchJudge;

/// About when an average player has each of its items: the fights it is chosen for.
pub(super) const READY: [f64; 5] = [10.0, 16.0, 22.0, 28.0, 33.0];
/// Items that go on being tried after the first choice: the best ones then.
const SHORT_LIST: usize = 24;
/// Boots come with the second item at the latest: walking is most of what they are for, and
/// most of walking is outside of fights.
const BOOTS_BY: usize = 1;
/// Minutes an item that grows is taken to have been growing for.
const GROWN: f64 = 6.0;

/// The items of one champion being tried in one match. Several orders are weighed there, and most
/// of what they ask is the same: nothing is fought twice.
pub(super) struct Trial<'a, 'b> {
    pub(super) judge: &'a MatchJudge<'b>,
    /// The items that are of any use to it, which of them may be the first ones, and which do not
    /// go together.
    candidates: &'a [u32],
    places: &'a Places,
    apart: &'a Apart,
    /// What else was chosen, which all of them have to go with.
    going: &'a [u32],
    /// What the rarer ones have to be ahead by.
    pub(super) handicap: &'a Handicap,
    /// No boots are sold until a free pair comes, which is after the first item.
    awaits: bool,
    situation: Situation,
    /// By what is held, in the order it was bought, and the minute.
    known: RefCell<BTreeMap<(Vec<u32>, u64), f64>>,
}

/// An item as it is a few minutes after it was bought.
pub(crate) fn holding(judge: &MatchJudge, id: u32) -> HeldItem {
    let (book, me) = (judge.book, &judge.me.player);
    let sheet = book.items.iter().find(|sheet| sheet.id == id);
    let growth = sheet.and_then(|sheet| sheet.growth.first());
    let growth = growth.map(|g| g.ranged.as_deref().filter(|_| me.ranged).unwrap_or(g));
    HeldItem {
        id,
        units: growth.map_or(0.0, |g| units_after(g, me.lane, GROWN)),
    }
}

impl<'a, 'b> Trial<'a, 'b> {
    pub fn new(asked: &'a Question<'b>) -> Self {
        Trial {
            judge: &asked.judge,
            candidates: asked.request.candidates.as_deref().unwrap_or_default(),
            places: &asked.request.places,
            apart: &asked.request.apart,
            going: &asked.request.going,
            handicap: &asked.request.handicap,
            awaits: asked.request.player.free_boots.is_some(),
            situation: asked.judge.book.usual(),
            known: RefCell::default(),
        }
    }

    pub(super) fn value(&self, ids: &[u32], minute: f64) -> f64 {
        let asked = (ids.to_vec(), minute.to_bits());
        let known = self.known.borrow().get(&asked).copied();
        known.unwrap_or_else(|| {
            let value = self.fought(ids, minute);
            self.known.borrow_mut().insert(asked, value);
            value
        })
    }

    fn fought(&self, ids: &[u32], minute: f64) -> f64 {
        let held = Held::new(ids.iter().map(|&id| holding(self.judge, id)).collect());
        let weights = scene_weights(self.judge.me.lane, 0.0, &self.situation, minute);
        self.judge.worth(&held, weights, minute)
    }

    /// Seconds for its price that each of `list` gives on top of `held`, best first.
    fn ranked(&self, held: &[u32], list: &[u32], minute: f64) -> Vec<(f64, u32)> {
        let catalog = &self.judge.book.catalog;
        let base = self.value(held, minute);
        let mut all: Vec<(f64, u32)> = list
            .iter()
            .map(|&id| {
                let doubt = self.handicap.of(catalog, held, id);
                let more = self.value(&[held, &[id]].concat(), minute) - base - doubt;
                (more / catalog.price(id).max(1.0), id)
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        all
    }

    fn usable(&self, kind: Kind) -> Vec<u32> {
        let (all, ranged) = (&self.judge.book.catalog, self.judge.me.player.ranged);
        let mine = all
            .iter()
            .filter(|i| i.kind == kind && (ranged || !i.ranged_only));
        let ids = mine.map(|item| item.id);
        ids.filter(|id| self.candidates.contains(id)).collect()
    }

    /// Whether whoever has `held` and made the same choices builds `id` too.
    fn goes(&self, id: u32, held: &[u32]) -> bool {
        self.apart.goes(id, held) && self.apart.goes(id, self.going)
    }

    /// Whether `id` may be bought at `place`, `held` being what was bought before it and `items`
    /// all there is to choose from.
    fn may(&self, place: usize, id: u32, held: &[u32], items: &[u32]) -> bool {
        let catalog = &self.judge.book.catalog;
        let legal = |id: u32| catalog.legal(&[held, &[id]].concat());
        let fits = |id: u32| items.contains(&id) && self.goes(id, held) && legal(id);
        fits(id) && self.places.takes(place, id, fits)
    }

    /// The best of `boots` that go with what is held and with the `next` item. Where none does any
    /// will do: nobody goes without.
    fn pair(
        &self,
        held: &[u32],
        next: Option<u32>,
        boots: &[u32],
        minute: f64,
    ) -> Option<(f64, u32)> {
        let pairs = self.ranked(held, boots, minute);
        let with: Vec<u32> = held.iter().copied().chain(next).collect();
        let going = |held: &[u32]| pairs.iter().find(|(_, id)| self.goes(*id, held));
        let pair = going(&with).or_else(|| going(held)).or(pairs.first());
        pair.copied()
    }

    /// `count` first items, the best for their price, that `order` does not begin with.
    pub fn openings(&self, order: &[u32], count: usize) -> Vec<u32> {
        let items = self.usable(Kind::Finished);
        let first = order.iter().find(|id| items.contains(id));
        let ranked = self.ranked(&[], &items, READY[0]);
        let others = ranked
            .into_iter()
            .map(|(_, id)| id)
            .filter(|id| Some(id) != first && self.may(0, *id, &[], &items));
        others.take(count).collect()
    }

    pub fn order(&self) -> Vec<u32> {
        self.order_after(None)
    }

    /// The same with the first item chosen already.
    pub fn order_after(&self, first: Option<u32>) -> Vec<u32> {
        let mut items = self.usable(Kind::Finished);
        let boots = self.usable(Kind::Boots);
        let mut held: Vec<u32> = Vec::new();
        let mut shod = false;
        for (place, minute) in READY.into_iter().enumerate() {
            let ranked = self.ranked(&held, &items, minute);
            let wanted = |id: u32| place > 0 || first.is_none_or(|first| first == id);
            let next = |held: &[u32]| {
                let fits = |id: u32| wanted(id) && self.may(place, id, held, &items);
                ranked.iter().copied().find(|&(_, id)| fits(id))
            };
            let mut best = next(&held);
            if !shod {
                let pair = self.pair(&held, best.map(|(_, id)| id), &boots, minute);
                let sooner =
                    |pair: &(f64, u32)| !self.awaits && best.is_none_or(|item| pair.0 > item.0);
                if let Some((_, id)) = pair.filter(|pair| place >= BOOTS_BY || sooner(pair)) {
                    held.push(id);
                    shod = true;
                    best = next(&held).or(best);
                }
            }
            held.extend(best.map(|(_, id)| id));
            // Whatever may come next stays, however far behind the best it is.
            let stays = |at: usize, id: u32| at < SHORT_LIST || self.places.lists(place + 1, id);
            let left = ranked.into_iter().map(|(_, id)| id);
            let left = left.filter(|&id| self.goes(id, &held)).enumerate();
            let left = left.filter(|&(at, id)| stays(at, id) && !held.contains(&id));
            items = left.map(|(_, id)| id).collect();
        }
        held
    }
}
