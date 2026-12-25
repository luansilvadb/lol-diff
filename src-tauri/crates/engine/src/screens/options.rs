//! An item of a build as something to buy now: what it still takes, the part already affordable
//! and why it is worth it.

use serde::Serialize;

use super::match_request::MatchMe;
use crate::js::max;
use crate::{next_purchase, plan_item, Build, Db, EngineError, Purchase, TextKey};

/// The stats that have a name to show.
const NAMED: &[&str] = &[
    "ad", "ap", "hp", "armor", "mr", "as", "crit", "haste", "lethality", "armorPen", "magicPen", "magicPenFlat",
    "lifesteal", "omnivamp", "hsp", "mana", "manaRegen", "hpRegen", "tenacity", "ms", "msPct",
];
const SHOWN_STATS: usize = 3;

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ItemOption {
    pub id: u32,
    pub cost: f64,
    pub missing: f64,
    // The biggest part affordable right now, when it is not the whole item.
    pub buy: Option<Purchase>,
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub reasons: Vec<TextKey>,
    // Key stats of a core item, shown when nothing else explains it.
    pub stats: Vec<String>,
}

#[derive(Default)]
pub struct Why {
    pub reasons: Vec<TextKey>,
    pub stats: Vec<String>,
}

pub(super) fn missing(cost: f64, gold: f64) -> f64 {
    max(0.0, cost - gold)
}

pub fn reasons_for(db: &Db, build: &Build, id: u32) -> Why {
    let told = |reasons: &[TextKey]| Why { reasons: reasons.to_vec(), stats: Vec::new() };
    let next = build.next.value().filter(|next| next.id == id).and_then(|next| next.reasons.as_deref());
    if let Some(reasons) = next.filter(|reasons| !reasons.is_empty()) {
        return told(reasons);
    }
    if let Some(boots) = build.boots.as_ref().filter(|boots| boots.id == id) {
        if !boots.reasons.is_empty() {
            return told(&boots.reasons);
        }
    }
    let entry = build.core.iter().chain(&build.later).chain(&build.situational).find(|entry| entry.id == id);
    if let Some(entry) = entry.filter(|entry| !entry.reasons.is_empty()) {
        return told(&entry.reasons);
    }
    // What it gives says the most of one without a reason.
    let stats = entry.and_then(|entry| entry.stats.clone()).filter(|stats| !stats.is_empty());
    Why { reasons: Vec::new(), stats: stats.unwrap_or_else(|| named_stats(db, id)) }
}

/// The first few stats an item gives, by the names the texts have for them.
pub(crate) fn named_stats(db: &Db, id: u32) -> Vec<String> {
    let given = db.item(id).map(|item| item.features.stats.keys());
    let named = given.into_iter().flatten().filter(|stat| NAMED.contains(&stat.as_str()));
    named.take(SHOWN_STATS).cloned().collect()
}

/// Any item of the build as an option: the purchase planner prices it against the inventory.
pub fn option_for(db: &Db, me: &MatchMe, build: &Build, id: u32) -> Result<ItemOption, EngineError> {
    let boots = build.boots.as_ref().filter(|boots| boots.id == id);
    let full = [id];
    let alone = if boots.is_some() { &full[..0] } else { &full[..] };
    let hidden = me.hidden_boots.as_ref();
    let plan = next_purchase(db, alone, boots, &me.items, Some(me.gold), hidden)?;
    let cost = match &plan {
        Some(plan) => plan.cost,
        None => plan_item(db, id, &me.items)?.cost,
    };
    let buy = plan.and_then(|plan| plan.buy).filter(|buy| buy.id != id);
    let why = reasons_for(db, build, id);
    Ok(ItemOption { id, cost, missing: missing(cost, me.gold), buy, reasons: why.reasons, stats: why.stats })
}
