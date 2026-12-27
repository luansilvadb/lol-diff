//! Someone as they were at an earlier minute of a match that is over, from what they ended with.

use advisor::economy::income::{gold_at, level_at};
use advisor::{visit_gap, Kind, Lane, Opening, Owned, Player, Slots, Timeline};

use super::{Actor, Perks, Skills};
use crate::book::Book;
use crate::known::{dated, spent, Item};

/// What is known of a player once the match is over.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ended<'a> {
    pub champion: &'a str,
    pub lane: Lane,
    /// Length of the match.
    pub minutes: f64,
    pub level: u8,
    pub gold: f64,
    pub items: &'a [u32],
    pub keystone: u32,
    pub spells: &'a [u32],
}

/// Starting items are sold for want of room at about this minute.
const KEPT: f64 = 22.0;

/// The item that this one turned out of, whose growth is followed from the day it was bought.
fn origin(book: &Book, id: u32) -> u32 {
    let before = |id: u32| {
        let turned = |from: &&gamedata::gear::ItemSheet| {
            let mut growths = from.growth.iter();
            growths.any(|growth| growth.becomes == Some(id))
        };
        book.items.iter().find(turned).map(|from| from.id)
    };
    let mut first = id;
    // Nothing turns more often than this, unless the data goes round in circles.
    for _ in 0..5 {
        first = before(first).unwrap_or(first);
    }
    first
}

/// The support's item while its quest was still going: the finished forms are chosen at its end.
fn quest(book: &Book, lane: Lane, id: u32, minute: f64) -> u32 {
    let turns = |id: u32| {
        let sheet = book.items.iter().find(|sheet| sheet.id == id);
        sheet.is_some_and(|sheet| sheet.growth.iter().any(|g| g.becomes.is_some()))
    };
    let is_support = |id: u32| book.catalog.get(id).map(|i| i.kind) == Some(Kind::Support);
    let mut sold = book.items.iter().map(|sheet| sheet.id);
    let Some(first) = sold.find(|&id| is_support(id) && turns(id)) else {
        return id;
    };
    if !is_support(id) || id == first {
        return id;
    }
    let player = Player {
        lane,
        owned: vec![Owned {
            id: first,
            since: 0.0,
        }],
        ..Player::default()
    };
    let opening = Opening::At(minute);
    let held = Timeline::run(&book.catalog, &player, &[], opening, minute);
    let held = held.held_at(&book.catalog, minute);
    if held.items().iter().any(|item| turns(item.id)) {
        first
    } else {
        id
    }
}

/// What they walked out of base with, which is sold long before the match is over and so not among
/// the items of the end. Kept while there is room and nothing else to spend that gold on.
fn started(book: &Book, ended: &Ended, minute: f64, owned: &[Owned], earned: f64) -> Vec<Owned> {
    let usual = book.typical.build(ended.champion, ended.lane);
    let start = usual.map(|build| build.start.clone()).unwrap_or_default();
    let spare = earned - spent(&book.catalog, owned.iter().map(|o| o.id));
    let starter = |id: &u32| {
        book.catalog
            .get(*id)
            .is_some_and(|i| i.kind == Kind::Starter)
    };
    let there = minute < KEPT && spare >= spent(&book.catalog, start.iter().copied());
    let kept = start.into_iter().filter(|id| there && starter(id));
    kept.map(|id| Owned { id, since: 0.0 }).collect()
}

impl Actor {
    /// Gold and levels are taken to have come at the lane's rhythm, stretched to where this player
    /// ended; the items of the end are bought in turn as that gold allows, parts first.
    pub fn past(book: &Book, ended: &Ended, minute: f64) -> Actor {
        let (catalog, lane, end) = (&book.catalog, ended.lane, ended.minutes);
        let lasting = |id: &u32| catalog.get(*id).is_some_and(|i| i.kind != Kind::Extra);
        let items = ended.items.iter().copied().filter(lasting);
        let items: Vec<Item> = items.map(|id| Item { id, since: None }).collect();
        let total = ended.gold.max(spent(catalog, items.iter().map(|i| i.id)));
        let earned = |at: f64| total * gold_at(lane, at) / gold_at(lane, end).max(1.0);
        // On average the last trip to base was half a gap ago; what came in since is unspent.
        let shop = (minute - visit_gap(minute) / 2.0).max(0.0);
        let mut bought = dated(catalog, lane, end, total, &items);
        bought.sort_by(|a, b| a.since.total_cmp(&b.since));
        for item in &mut bought {
            item.id = origin(book, quest(book, lane, item.id, minute));
        }
        let (owned, later): (Vec<Owned>, Vec<Owned>) =
            bought.into_iter().partition(|item| item.since <= shop);
        let order: Vec<u32> = later.iter().map(|item| item.id).collect();
        let started = started(book, ended, minute, &owned, earned(shop));
        let owned = [started, owned].concat();
        let shopper = Player {
            lane,
            ranged: book.ranged(ended.champion),
            minute: shop,
            gold: (earned(shop) - spent(catalog, owned.iter().map(|o| o.id))).max(0.0),
            earned: earned(shop),
            owned,
            slots: Slots {
                boots_apart: lane == Lane::Bottom,
                ..Slots::default()
            },
            ..Player::default()
        };
        let timeline = Timeline::run(catalog, &shopper, &order, Opening::At(shop), minute);
        let grown = (level_at(lane, minute) - 1.0) / (level_at(lane, end) - 1.0).max(1.0);
        let usual = book.typical.build(ended.champion, lane);
        Actor {
            champion: ended.champion.to_string(),
            lane,
            perks: Perks {
                runes: vec![ended.keystone],
                shards: usual.map(|build| build.shards.clone()).unwrap_or_default(),
                spells: ended.spells.to_vec(),
                skills: Skills::usual(usual),
                ..Perks::default()
            },
            level: 1.0 + (f64::from(ended.level) - 1.0).max(0.0) * grown.min(1.0),
            player: Player {
                minute,
                earned: earned(minute),
                ..shopper
            },
            timeline,
        }
    }
}
