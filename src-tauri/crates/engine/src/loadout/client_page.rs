//! Choosing among the rune pages the client itself recommends (core/lcu/perks.ts).

use serde::{Deserialize, Serialize};

use crate::{Field, RunePage};

/// What closest_page reads of a page. The client may leave any of it out.
pub trait PageIds {
    fn primary_style_id(&self) -> Option<f64>;
    fn sub_style_id(&self) -> Option<f64>;
    fn perk_ids(&self) -> Vec<Option<f64>>;
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ClientPage {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(type = "number"))]
    pub primary_style_id: Field<f64>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(type = "number"))]
    pub sub_style_id: Field<f64>,
    #[cfg_attr(test, ts(type = "number[]"))]
    pub selected_perk_ids: Vec<Option<f64>>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(type = "number[]"))]
    pub spells: Field<Vec<Option<f64>>>,
}

impl PageIds for ClientPage {
    fn primary_style_id(&self) -> Option<f64> {
        self.primary_style_id.value().copied()
    }

    fn sub_style_id(&self) -> Option<f64> {
        self.sub_style_id.value().copied()
    }

    fn perk_ids(&self) -> Vec<Option<f64>> {
        self.selected_perk_ids.clone()
    }
}

impl PageIds for RunePage {
    fn primary_style_id(&self) -> Option<f64> {
        Some(f64::from(self.primary_style_id))
    }

    fn sub_style_id(&self) -> Option<f64> {
        Some(f64::from(self.sub_style_id))
    }

    fn perk_ids(&self) -> Vec<Option<f64>> {
        self.selected_perk_ids.iter().map(|&id| Some(f64::from(id))).collect()
    }
}

/// Of the pages the client recommends, the one closest to the matchup-tuned page: same
/// keystone first, then the same trees and the most shared runes. The first of equals.
pub fn closest_page<'a, P: PageIds>(pages: &'a [P], ours: &RunePage) -> Option<&'a P> {
    let wanted = ours.perk_ids();
    let score = |page: &P| {
        let perks = page.perk_ids();
        let keystone = if perks.first() == wanted.first() { 10 } else { 0 };
        let primary = if page.primary_style_id() == Some(f64::from(ours.primary_style_id)) { 3 } else { 0 };
        let sub = if page.sub_style_id() == Some(f64::from(ours.sub_style_id)) { 2 } else { 0 };
        keystone + primary + sub + perks.iter().filter(|perk| wanted.contains(perk)).count()
    };
    let mut best: Option<(&P, usize)> = None;
    for page in pages {
        let points = score(page);
        if best.is_none_or(|(_, most)| points > most) {
            best = Some((page, points));
        }
    }
    best.map(|(page, _)| page)
}
