//! A recommendation as the build the screens draw.

use super::answer::Plan;
use super::perks::Perks;
use super::shelf::{is_any_boots, is_boots};
use crate::attributes::ItemNumbers;
use crate::js::or_zero;
use crate::live::{best_purchase, cost_within};
use crate::screens::named_stats;
use crate::{
    plan_item, Boots, Build, BuildItem, Db, EngineError, Field, HiddenBoots, ItemIds, NextPurchase, Part, Purchase,
    RecommendedRunes, Spells, Starter,
};

/// The first items are what a build is about.
const CORE: usize = 3;
const START_GOLD: f64 = 500.0;
const HEALTH_POTION: u32 = 2003;

/// The player's inventory in a running match.
pub(crate) struct Inventory<'a> {
    pub items: &'a ItemIds,
    pub gold: f64,
    pub hidden: Option<&'a HiddenBoots>,
    /// No boots are sold to the player yet.
    pub boots_wait: bool,
}

impl Inventory<'_> {
    /// What can go into an item: the boots nobody lists, too.
    pub fn parts(&self) -> ItemIds {
        let hidden = self.hidden.and_then(|hidden| hidden.id.value().copied()).filter(|&id| id != 0.0);
        self.items.iter().copied().chain(hidden.map(Some)).collect()
    }
}

// The rest of the first gold goes into potions.
fn starters(db: &Db, start: Option<u32>) -> Vec<Starter> {
    let price = |id: u32| db.item(id).map(|item| or_zero(item.gold("total")));
    let Some((id, paid)) = start.and_then(|id| Some((id, price(id)?))) else { return Vec::new() };
    let potion = price(HEALTH_POTION).filter(|&price| price > 0.0);
    let potions = potion.map_or(0.0, |price| ((START_GOLD - paid) / price).floor());
    let mut all = vec![Starter { id, count: 1 }];
    if potions >= 1.0 {
        all.push(Starter { id: HEALTH_POTION, count: potions as u32 });
    }
    all
}

/// The item worked towards now, the first of the order whatever the gold covers, and what to buy on
/// the way to it.
fn next(db: &Db, plan: &Plan, held: &Inventory) -> Result<Option<NextPurchase>, EngineError> {
    let sold = |id: &u32| !(held.boots_wait && is_any_boots(db, *id));
    let Some(&id) = plan.order.iter().find(|&id| db.item(*id).is_some() && sold(id)) else { return Ok(None) };
    let parts = held.parts();
    let tree = plan_item(db, id, &parts)?;
    let buy = match plan.buy.as_ref().map(|buy| buy.iter().copied().find(sold)) {
        // Nobody weighed the purchase yet: the biggest part the gold covers.
        None => best_purchase(&tree, held.gold),
        Some(None) => None,
        Some(Some(first)) => match cost_within(&tree, first) {
            // Plain boots may come first, and are no part of it.
            None if db.item(first).is_some() => Some(Purchase { id: first, cost: plan_item(db, first, &parts)?.cost }),
            part => part,
        },
    };
    Ok(Some(NextPurchase {
        id,
        cost: tree.cost,
        buy,
        parts: tree.children.iter().map(|part| Part { id: part.id, owned: part.owned, cost: part.cost }).collect(),
        reasons: Some(plan.why.of(id).to_vec()).filter(|reasons| !reasons.is_empty()),
    }))
}

// None without a page, or with a rune this base does not have.
fn runes(db: &Db, perks: &Perks) -> Result<Option<RecommendedRunes>, EngineError> {
    let trees = &db.runes().trees;
    if trees.iter().any(|tree| tree.slots.is_empty()) {
        return Err(EngineError::IncompleteRunes);
    }
    let tree = |place: usize| {
        let id = perks.runes.get(place)?;
        trees.iter().find(|tree| tree.slots.iter().flatten().any(|rune| rune.id == *id)).map(|tree| tree.id)
    };
    // The keystone is the first of its tree's four.
    Ok(tree(0).zip(tree(4)).map(|(primary_style_id, sub_style_id)| RecommendedRunes {
        primary_style_id,
        sub_style_id,
        selected_perk_ids: perks.runes.iter().chain(&perks.shards).copied().collect(),
        reasons: perks.reason.iter().map(ToString::to_string).collect(),
    }))
}

/// Puts what `plan` recommends in `build`; `held` in a running match only.
pub(crate) fn put(db: &Db, build: &mut Build, plan: &Plan, held: Option<&Inventory>) -> Result<(), EngineError> {
    let reasons = |id: u32| plan.why.of(id).to_vec();
    let known = |id: &u32| db.item(*id).is_some();
    let order: Vec<u32> = plan.whole.iter().copied().filter(known).collect();
    let owned = |id: u32| !plan.order.contains(&id);
    let item = |id: u32| BuildItem {
        id,
        stats: Some(named_stats(db, id)),
        owned: held.map(|_| owned(id)),
        reasons: reasons(id),
    };
    let (boots, items): (Vec<u32>, Vec<u32>) = order.iter().partition(|&&id| is_boots(db, id));
    build.runes = runes(db, &plan.perks)?;
    build.spells = Spells { ids: plan.perks.spells.clone() };
    build.skills = plan.skills.shown();
    build.starters = starters(db, plan.start);
    build.boots = boots.first().map(|&id| Boots {
        id,
        upgrade: db.item(id).and_then(|item| item.into.first().copied()).filter(|&id| id != 0),
        reasons: reasons(id),
    });
    build.core = items.iter().take(CORE).map(|&id| item(id)).collect();
    build.later = items.iter().skip(CORE).map(|&id| item(id)).collect();
    let others = plan.alternatives(db).into_iter();
    build.situational = others.map(|id| BuildItem { stats: None, owned: None, ..item(id) }).collect();
    build.full = items;
    build.order = order;
    build.next = match held {
        Some(held) => Field::from(next(db, plan, held)?),
        None => Field::Absent,
    };
    Ok(())
}
