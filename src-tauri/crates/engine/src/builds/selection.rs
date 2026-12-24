//! Picking the build item by item out of the scored legendaries. Items are told apart by
//! identity, not id: a database may list an id twice.

use gamedata::Item;

use super::item_scoring::conflicts;
use super::score_items::Scored;
use super::synergy::synergy_score;
use super::weights::weight;
use crate::js::{descending, or_zero};
use crate::ItemStyle;

pub(super) fn holds(items: &[&Item], item: &Item) -> bool {
    items.iter().any(|&held| std::ptr::eq(held, item))
}

// Adds items to `chosen` up to `size`: each time the one worth the most next to what is
// already there, never one whose passive is already in the build.
pub(super) fn grow<'a>(scored: &[Scored<'a>], chosen: &[&'a Item], size: usize, sit_weight: f64, cls: ItemStyle) -> Vec<&'a Item> {
    let mut out = chosen.to_vec();
    while out.len() < size {
        let mut best = None;
        let mut best_value = f64::NEG_INFINITY;
        for s in scored {
            if holds(&out, s.item) || conflicts(s.item, &out) {
                continue;
            }
            let value = s.base + s.sit_score * sit_weight + synergy_score(s.item, &out, cls);
            if value > best_value {
                best = Some(s.item);
                best_value = value;
            }
        }
        let Some(item) = best else { break };
        out.push(item);
    }
    out
}

// Crit items only for the styles that build crit (no Yun Tal on Garen).
pub(super) fn pick_situational<'s, 'a>(scored: &'s [Scored<'a>], taken: &[&Item], cls: ItemStyle) -> Vec<&'s Scored<'a>> {
    let crits = or_zero(weight(cls, "crit")) >= 0.5;
    let mut candidates: Vec<&Scored> = scored
        .iter()
        .filter(|x| x.sit_score > 0.0 && x.base > 0.6 && (crits || !x.item.features.stats.contains_key("crit")))
        .collect();
    candidates.sort_by(|a, b| descending(a.sit_score + a.base * 0.4, b.sit_score + b.base * 0.4));
    let mut picked: Vec<&Scored> = Vec::new();
    for s in candidates {
        if picked.len() >= 5 {
            break;
        }
        let held: Vec<&Item> = taken.iter().copied().chain(picked.iter().map(|x| x.item)).collect();
        if !holds(taken, s.item) && !conflicts(s.item, &held) {
            picked.push(s);
        }
    }
    picked
}
