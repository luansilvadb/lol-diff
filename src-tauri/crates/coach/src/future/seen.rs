//! Someone at a moment that was watched: nothing is asked about what they do later.

use advisor::{Lane, Opening, Player, Timeline};

use super::{Actor, Perks, Skills};
use crate::book::Book;
use crate::known::{dated, Item};

/// What was seen of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seen<'a> {
    pub champion: &'a str,
    pub lane: Lane,
    pub minute: f64,
    pub level: u8,
    /// Earned so far.
    pub gold: f64,
    pub items: &'a [u32],
    pub keystone: u32,
    pub spells: &'a [u32],
}

impl Actor {
    pub fn seen(book: &Book, seen: &Seen) -> Actor {
        let (catalog, minute) = (&book.catalog, seen.minute);
        let items: Vec<Item> = seen
            .items
            .iter()
            .map(|&id| Item { id, since: None })
            .collect();
        let player = Player {
            lane: seen.lane,
            ranged: book.ranged(seen.champion),
            minute,
            earned: seen.gold,
            owned: dated(catalog, seen.lane, minute, seen.gold, &items),
            ..Player::default()
        };
        let usual = book.typical.build(seen.champion, seen.lane);
        Actor {
            champion: seen.champion.to_string(),
            lane: seen.lane,
            perks: Perks {
                runes: vec![seen.keystone],
                shards: usual.map(|build| build.shards.clone()).unwrap_or_default(),
                spells: seen.spells.to_vec(),
                skills: Skills::usual(usual),
                ..Perks::default()
            },
            level: f64::from(seen.level),
            timeline: Timeline::run(catalog, &player, &[], Opening::At(minute + 1.0), minute),
            player,
        }
    }
}
