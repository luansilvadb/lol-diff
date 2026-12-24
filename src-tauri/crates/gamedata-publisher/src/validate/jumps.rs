//! The numbers that differ between two databases: champion base stats, item prices, item stats
//! and item effect numbers.

use gamedata::{GoldValue, Item, OrderedMap};

use super::Database;
use crate::limits::MAX_RATIO;

#[derive(Clone, Debug, PartialEq)]
pub struct NumberChange {
    pub what: String,
    /// The same by id, without the name, which a patch may reword.
    pub subject: String,
    pub from: f64,
    pub to: f64,
}

impl NumberChange {
    /// More than doubled or less than halved; from or to zero counts.
    pub fn jumps(&self) -> bool {
        self.to > self.from * MAX_RATIO || self.to < self.from / MAX_RATIO
    }
}

impl std::fmt::Display for NumberChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} -> {}", self.what, self.from, self.to)
    }
}

// Only numbers both sides have: a stat that appears or goes is a rework, not a jump.
fn compare((who, id): (&str, &str), before: &OrderedMap<f64>, after: &OrderedMap<f64>, out: &mut Vec<NumberChange>) {
    for (name, &to) in after {
        if let Some(&from) = before.get(name).filter(|&&from| from != to) {
            out.push(NumberChange { what: format!("{who} {name}"), subject: format!("{id} {name}"), from, to });
        }
    }
}

fn price(item: &Item) -> OrderedMap<f64> {
    match item.gold.get("total") {
        Some(GoldValue::Amount(total)) => [("price".to_string(), *total)].into_iter().collect(),
        _ => OrderedMap::new(),
    }
}

pub(super) fn number_changes(published: &Database, candidate: &Database) -> Vec<NumberChange> {
    let mut out = Vec::new();
    for champion in &candidate.champions {
        if let Some(before) = published.champions.iter().find(|c| c.id == champion.id) {
            let id = format!("champion {}", champion.id);
            compare((&champion.id, &id), &before.stats, &champion.stats, &mut out);
        }
    }
    let none = OrderedMap::new();
    for item in &candidate.items {
        if let Some(before) = published.items.iter().find(|i| i.id == item.id) {
            let who = format!("{} ({})", item.name_en, item.id);
            let id = format!("item {}", item.id);
            compare((&who, &id), &price(before), &price(item), &mut out);
            compare((&who, &id), &before.features.stats, &item.features.stats, &mut out);
            let effects = |item: &Item| item.features.values.clone().unwrap_or_else(|| none.clone());
            let (who, id) = (format!("{who} effect"), format!("{id} effect"));
            compare((&who, &id), &effects(before), &effects(item), &mut out);
        }
    }
    out
}
