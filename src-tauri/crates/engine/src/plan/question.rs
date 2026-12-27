//! A match as it is asked about. Plain values only, all of them the match's own: with the same
//! database the same question gets the same answer, so one that was saved can be asked again.

use advisor::{Previous, Situation};
use coach::{Item, Lane, Match, Seat};
use serde::{Deserialize, Serialize};

use super::book::Book;

/// An item someone holds, and the minute it was first seen when somebody was watching.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SeenItem {
    pub id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub since: Option<f64>,
}

/// One of the ten. What is absent is not known.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[cfg_attr(test, derive(ts_rs::TS), ts(optional_fields))]
pub struct ItemSeat {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub champion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<SeenItem>>,
    /// Alone, the rest of the page is what the champion usually takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keystone: Option<u32>,
    /// The six runes, the keystone first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runes: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shards: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spells: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranks: Option<[u8; 4]>,
    /// The order the abilities are ranked up in, a letter a level: what is bought goes with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skills: Option<String>,
    /// Kills and assists, told only while they bring free boots sooner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub takedowns: Option<u32>,
}

/// The recommendation before this one and the state of the match it was weighed against.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LastPlan {
    pub order: Vec<u32>,
    /// What it said to buy with the gold there was.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(test, ts(optional, as = "Option<Vec<u32>>"))]
    pub buy: Vec<u32>,
    pub minute: f64,
    pub earned: f64,
    pub owned: Vec<u32>,
    pub towers_down: u32,
    pub gold_lead: f64,
    pub leads: Vec<f64>,
    pub enemy_items: u32,
    /// Somebody of the match is another since, so all of it is weighed again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(test, ts(optional, as = "Option<bool>"))]
    pub reopened: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[cfg_attr(test, derive(ts_rs::TS), ts(optional_fields))]
pub struct ItemQuestion {
    pub minute: f64,
    pub me: ItemSeat,
    pub allies: Vec<ItemSeat>,
    pub enemies: Vec<ItemSeat>,
    /// Gold not spent yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gold: Option<f64>,
    /// Of both sides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub towers_down: Option<u32>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(test, ts(as = "Option<bool>"))]
    pub in_base: bool,
    /// Minute of my last purchase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_purchase: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous: Option<LastPlan>,
}

impl From<Previous> for LastPlan {
    fn from(Previous { order, buy, minute, earned, owned, situation, reopened }: Previous) -> Self {
        let Situation { towers_down, gold_lead, leads, enemy_items, .. } = situation;
        LastPlan { order, buy, minute, earned, owned, towers_down, gold_lead, leads, enemy_items, reopened }
    }
}

impl From<&LastPlan> for Previous {
    fn from(last: &LastPlan) -> Self {
        // How deadly fights are is the table's to say, and nobody reads it from here.
        let situation = Situation {
            towers_down: last.towers_down,
            gold_lead: last.gold_lead,
            leads: last.leads.clone(),
            enemy_items: last.enemy_items,
            ..Situation::default()
        };
        let LastPlan { order, buy, minute, earned, owned, reopened, .. } = last.clone();
        Previous { order, buy, minute, earned, owned, situation, reopened }
    }
}

impl ItemSeat {
    // A keystone alone would read as a page with nothing else on it.
    fn page(&self, book: &Book) -> Option<Vec<u32>> {
        let keystone = match (&self.runes, self.keystone) {
            (Some(runes), _) => return Some(runes.clone()),
            (None, keystone) => keystone?,
        };
        let usual = book.usual(self.champion.as_deref()?, self.role.as_deref())?;
        let others = usual.runes.iter().skip(1).copied();
        Some(std::iter::once(keystone).chain(others).collect())
    }

    pub(super) fn seat(&self, book: &Book) -> Seat {
        let items = self.items.as_ref();
        Seat {
            champion: self.champion.clone(),
            lane: self.role.as_deref().and_then(Lane::from_role),
            level: self.level,
            items: items.map(|items| items.iter().map(|&SeenItem { id, since }| Item { id, since }).collect()),
            runes: self.page(book),
            shards: self.shards.clone(),
            spells: self.spells.clone(),
            ranks: self.ranks,
            skills: self.skills.clone(),
            score: self.takedowns.map(|takedowns| [takedowns, 0, 0]),
            ..Seat::default()
        }
    }
}

impl ItemQuestion {
    pub(super) fn known(&self, book: &Book) -> Match {
        let seats = |seats: &[ItemSeat]| seats.iter().map(|seat| seat.seat(book)).collect();
        Match {
            minute: self.minute,
            me: self.me.seat(book),
            allies: seats(&self.allies),
            enemies: seats(&self.enemies),
            gold: self.gold,
            towers_down: self.towers_down,
            in_base: self.in_base,
            last_purchase: self.last_purchase,
            previous: self.previous.as_ref().map(Previous::from),
        }
    }

    pub(super) fn held(&self) -> impl Iterator<Item = u32> + '_ {
        self.me.items.iter().flatten().map(|item| item.id)
    }
}
