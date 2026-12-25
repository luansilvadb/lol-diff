//! Someone in a fight, real or standing for an unknown player, with the match ahead of them.

use std::collections::BTreeMap;

use advisor::economy::income::{gold_at, level_at, projected_level};
use advisor::{Held, Lane, Opening, Player, Slots, Timeline};

use super::imagined::imagined;
use super::shopping::remaining;
use crate::book::Book;
use crate::known::{dated, earned, spent, Placed};
use crate::skills::Ranks;
use crate::typical::Build;

/// Nothing is asked about later minutes than this many from now.
const AHEAD: f64 = 34.0;
/// Someone who is not me is taken to be on the way: this many minutes from the next purchase.
const NEXT_VISIT: f64 = 1.0;
/// Part of a gold lead that is also a lead in experience.
const LEAD_IN_LEVELS: f64 = 0.5;

/// The ranks of someone's abilities.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Skills {
    /// These now, where anybody saw them, and by this order from there on.
    Going { seen: Option<Ranks>, order: String },
    /// These at any level, to be weighed.
    Fixed(Ranks),
}

impl Skills {
    /// Those of someone who goes by `build`.
    pub fn usual(build: Option<&Build>) -> Skills {
        Skills::Going {
            seen: None,
            order: build.map(|build| build.skills.clone()).unwrap_or_default(),
        }
    }
}

impl Default for Skills {
    fn default() -> Self {
        Skills::usual(None)
    }
}

/// Everything but items that a player brought to the match.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Perks {
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
    pub skills: Skills,
    /// As they are now.
    pub counters: BTreeMap<String, f64>,
}

#[derive(Clone, Debug)]
pub(crate) struct Actor {
    pub champion: String,
    pub lane: Lane,
    pub perks: Perks,
    /// The level now.
    pub level: f64,
    pub player: Player,
    /// Their purchases from here on.
    pub(super) timeline: Timeline,
}

impl Actor {
    /// `champion` plays the seat: the one it names, or a stand-in.
    pub fn new(book: &Book, placed: &Placed, champion: &str, minute: f64) -> Actor {
        let build = book.typical.build(champion, placed.lane);
        let build = build.cloned().unwrap_or_default();
        Actor::buying(book, placed, champion, build, minute)
    }

    /// The same going by `build`.
    pub fn buying(
        book: &Book,
        placed: &Placed,
        champion: &str,
        build: Build,
        minute: f64,
    ) -> Actor {
        let (seat, lane) = (&placed.seat, placed.lane);
        let ranged = book.ranged(champion);
        let inventory = seat.items.as_ref();
        let worth = inventory.map(|items| spent(&book.catalog, items.iter().map(|i| i.id)));
        let earned = earned(lane, minute, seat.earned, worth, seat.score);
        let slots = Slots {
            boots_apart: lane == Lane::Bottom,
            ..Slots::default()
        };
        let start = Player {
            lane,
            ranged,
            slots,
            ..Player::default()
        };
        let owned = match inventory {
            Some(items) => dated(&book.catalog, lane, minute, earned, items),
            None => imagined(&book.catalog, &start, &build, minute),
        };
        let worth = spent(&book.catalog, owned.iter().map(|o| o.id));
        let player = Player {
            minute,
            gold: (earned - worth).max(0.0),
            earned,
            owned,
            ..start
        };
        let order = remaining(&book.catalog, &player, &build.order);
        let opening = Opening::At(minute + NEXT_VISIT);
        let timeline = Timeline::run(&book.catalog, &player, &order, opening, minute + AHEAD);
        let known =
            |given: &Option<Vec<u32>>, usual: &Vec<u32>| given.as_ref().unwrap_or(usual).clone();
        Actor {
            champion: champion.to_string(),
            lane,
            perks: Perks {
                runes: known(&seat.runes, &build.runes),
                shards: known(&seat.shards, &build.shards),
                spells: known(&seat.spells, &build.spells),
                skills: Skills::Going {
                    seen: seat.ranks,
                    order: build.skills.clone(),
                },
                counters: seat.counters.clone(),
            },
            level: seat
                .level
                .map_or_else(|| usual_level(lane, minute, earned), f64::from),
            player,
            timeline,
        }
    }

    /// The same person standing as `player` does and buying `order` from here on.
    pub fn following(&self, book: &Book, player: &Player, order: &[u32]) -> Actor {
        let minute = player.minute;
        let opening = Opening::At(minute + NEXT_VISIT);
        Actor {
            player: player.clone(),
            timeline: Timeline::run(&book.catalog, player, order, opening, minute + AHEAD),
            ..self.clone()
        }
    }

    /// What the table says is still to be bought by someone standing as `player` does.
    pub fn usual_order(&self, book: &Book, player: &Player) -> Vec<u32> {
        let build = book.typical.build(&self.champion, self.lane);
        build.map_or_else(Vec::new, |build| {
            remaining(&book.catalog, player, &build.order)
        })
    }

    /// The same person with other runes, shards or spells.
    pub fn with_perks(&self, perks: Perks) -> Actor {
        Actor {
            perks,
            ..self.clone()
        }
    }

    pub fn level_at(&self, minute: f64) -> u8 {
        let level = projected_level(self.lane, self.player.minute, self.level, minute);
        level.round() as u8
    }

    /// Stacks seen now, for the fights right ahead; for later ones the sheet's own estimate for the
    /// minute is better than a count that stood still.
    pub fn counters_at(&self, minute: f64) -> Vec<(String, f64)> {
        let now = minute - self.player.minute < 1.0;
        let known = self.perks.counters.iter().filter(|_| now);
        known.map(|(name, count)| (name.clone(), *count)).collect()
    }

    pub fn held_at(&self, book: &Book, minute: f64) -> Held {
        self.timeline.held_at(&book.catalog, minute)
    }

    /// Gold over what is usual in the lane.
    pub fn lead(&self) -> f64 {
        self.player.earned - gold_at(self.lane, self.player.minute)
    }
}

/// The level of someone whose level nobody saw: the lane's average, and part of the gold lead
/// at the rate gold and levels come together around this minute.
fn usual_level(lane: Lane, minute: f64, earned: f64) -> f64 {
    let level = level_at(lane, minute);
    let gold = (gold_at(lane, minute + 2.5) - gold_at(lane, (minute - 2.5).max(0.0))).max(1.0);
    let levels = level_at(lane, minute + 2.5) - level_at(lane, (minute - 2.5).max(0.0));
    let lead = (earned - gold_at(lane, minute)) * LEAD_IN_LEVELS;
    (level + lead * levels / gold).clamp(1.0, 18.0)
}
