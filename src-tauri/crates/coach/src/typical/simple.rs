//! What a champion buys when it always takes the item that gives it most for its price, on top of
//! what it already has, against the lanes' casts. The planner of `advisor` does better, but ten
//! times as slowly: to know what the others will be holding, this is enough.

use std::cell::RefCell;
use std::collections::BTreeMap;

use advisor::economy::growth::units_after;
use advisor::{scene_weights, Held, HeldItem, Kind, Situation};

use crate::judge::MatchJudge;

/// About when an average player has each of its items: the fights it is chosen for.
const READY: [f64; 5] = [10.0, 16.0, 22.0, 28.0, 33.0];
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
    judge: &'a MatchJudge<'b>,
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
    pub fn new(judge: &'a MatchJudge<'b>) -> Self {
        Trial {
            judge,
            situation: judge.book.usual(),
            known: RefCell::default(),
        }
    }

    fn value(&self, ids: &[u32], minute: f64) -> f64 {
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
                let more = self.value(&[held, &[id]].concat(), minute) - base;
                (more / catalog.price(id).max(1.0), id)
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        all
    }

    /// `count` first items, the best for their price, that `order` does not begin with.
    pub fn openings(&self, candidates: &[u32], order: &[u32], count: usize) -> Vec<u32> {
        let items = usable(self.judge, candidates, Kind::Finished);
        let first = order.iter().find(|id| items.contains(id));
        let ranked = self.ranked(&[], &items, READY[0]);
        let others = ranked
            .into_iter()
            .map(|(_, id)| id)
            .filter(|id| Some(id) != first);
        others.take(count).collect()
    }

    /// `candidates` are the items that are of any use to it.
    pub fn order(&self, candidates: &[u32]) -> Vec<u32> {
        self.order_after(candidates, None)
    }

    /// The same with the first item chosen already.
    pub fn order_after(&self, candidates: &[u32], first: Option<u32>) -> Vec<u32> {
        let catalog = &self.judge.book.catalog;
        let mut items = usable(self.judge, candidates, Kind::Finished);
        let boots = usable(self.judge, candidates, Kind::Boots);
        let mut held: Vec<u32> = Vec::new();
        let mut shod = false;
        for (place, minute) in READY.into_iter().enumerate() {
            let ranked = self.ranked(&held, &items, minute);
            let fits = |id: u32| catalog.legal(&[held.as_slice(), &[id]].concat());
            let wanted = |id: u32| place > 0 || first.is_none_or(|first| first == id);
            let best = ranked
                .iter()
                .copied()
                .find(|&(_, id)| wanted(id) && fits(id));
            if !shod {
                let pair = self.ranked(&held, &boots, minute).first().copied();
                let sooner = |pair: &(f64, u32)| best.is_none_or(|item| pair.0 > item.0);
                if let Some((_, id)) = pair.filter(|pair| place >= BOOTS_BY || sooner(pair)) {
                    held.push(id);
                    shod = true;
                }
            }
            held.extend(best.map(|(_, id)| id));
            items = ranked.into_iter().map(|(_, id)| id).collect();
            items.truncate(SHORT_LIST);
            items.retain(|id| !held.contains(id));
        }
        held
    }

    /// How much better `new` is than `old` in the same fights, as a share of what `old` brings over
    /// holding nothing: each as it stands when an average player has each of its items.
    pub fn better(&self, new: &[u32], old: &[u32]) -> f64 {
        let boots = |id: u32| {
            let item = self.judge.book.catalog.get(id);
            item.is_some_and(|item| item.kind == Kind::Boots)
        };
        let value = |order: &[u32]| -> f64 {
            let held = |place: usize| {
                let mut items = 0;
                let ready = order.iter().take_while(|&&id| {
                    items += usize::from(!boots(id));
                    items <= place + 1
                });
                ready.copied().collect::<Vec<u32>>()
            };
            let places = READY.into_iter().enumerate();
            places
                .map(|(place, minute)| self.value(&held(place), minute))
                .sum()
        };
        let (nothing, before) = (value(&[]), value(old));
        (value(new) - before) / (before - nothing).max(f64::MIN_POSITIVE)
    }
}

fn usable(judge: &MatchJudge, candidates: &[u32], kind: Kind) -> Vec<u32> {
    let all = judge.book.catalog.iter().filter(|i| i.kind == kind);
    let mine = all.filter(|i| judge.me.player.ranged || !i.ranged_only);
    let ids = mine.map(|item| item.id);
    ids.filter(|id| candidates.contains(id)).collect()
}
