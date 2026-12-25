//! What a champion buys when it always takes the item that gives it most for its price, on top of
//! what it already has, against the lanes' casts. The planner of `advisor` does better, but ten
//! times as slowly: to know what the others will be holding, this is enough.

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

struct Trial<'a, 'b> {
    judge: &'a MatchJudge<'b>,
    situation: Situation,
}

impl<'a, 'b> Trial<'a, 'b> {
    fn new(judge: &'a MatchJudge<'b>) -> Self {
        let situation = Situation::default();
        Trial { judge, situation }
    }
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

impl Trial<'_, '_> {
    fn value(&self, ids: &[u32], minute: f64) -> f64 {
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
}

/// `candidates` are the items that are of any use to it.
pub(super) fn simple(judge: &MatchJudge, candidates: &[u32]) -> Vec<u32> {
    let catalog = &judge.book.catalog;
    let trial = Trial::new(judge);
    let of = |kind: Kind| -> Vec<u32> {
        let usable = catalog
            .iter()
            .filter(|i| i.kind == kind && (judge.me.player.ranged || !i.ranged_only))
            .filter(|i| candidates.contains(&i.id));
        usable.map(|item| item.id).collect()
    };
    let (mut items, boots) = (of(Kind::Finished), of(Kind::Boots));
    let mut held: Vec<u32> = Vec::new();
    let mut shod = false;
    for (place, minute) in READY.into_iter().enumerate() {
        let ranked = trial.ranked(&held, &items, minute);
        let fits = |id: u32| catalog.legal(&[held.as_slice(), &[id]].concat());
        let best = ranked.iter().copied().find(|&(_, id)| fits(id));
        if !shod {
            let pair = trial.ranked(&held, &boots, minute).first().copied();
            let first = |pair: &(f64, u32)| best.is_none_or(|item| pair.0 > item.0);
            if let Some((_, id)) = pair.filter(|pair| place >= BOOTS_BY || first(pair)) {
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
pub(super) fn better(judge: &MatchJudge, new: &[u32], old: &[u32]) -> f64 {
    let trial = Trial::new(judge);
    let boots = |id: u32| {
        judge
            .book
            .catalog
            .get(id)
            .is_some_and(|i| i.kind == Kind::Boots)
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
            .map(|(place, minute)| trial.value(&held(place), minute))
            .sum()
    };
    let (nothing, before) = (value(&[]), value(old));
    (value(new) - before) / (before - nothing).max(f64::MIN_POSITIVE)
}
