//! What the caller knows. Only my champion is needed: everything else may be left out, in a match
//! or on the screens before one.

use std::collections::BTreeMap;

use advisor::{Lane, Previous};
use serde::{Deserialize, Serialize};

/// An item in someone's inventory.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    /// The minute it was first seen, when someone was watching.
    #[serde(default)]
    pub since: Option<f64>,
}

/// One of the ten players. What is `None` is filled in from what is usual: see `fill`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seat {
    /// The id of champions.json. Without it the seat is played by a few typical champions of its
    /// lane, and the answers are averaged.
    pub champion: Option<String>,
    /// Without it, the lane this champion is played in most that no one else on the team has.
    pub lane: Option<Lane>,
    pub level: Option<u8>,
    /// None is "not known", not an empty inventory.
    pub items: Option<Vec<Item>>,
    /// Gold earned in the whole match.
    pub earned: Option<f64>,
    /// Kills, deaths and assists. They tell when free boots come, and how much gold there is where
    /// neither it nor the items are known.
    pub score: Option<[u32; 3]>,
    /// The keystone and the other runes, the stat shards and the two summoner spells.
    pub runes: Option<Vec<u32>>,
    pub shards: Option<Vec<u32>>,
    pub spells: Option<Vec<u32>>,
    pub ranks: Option<[u8; 4]>,
    /// The order chosen for the abilities, a letter a level from the first on. The build goes with
    /// the one it finishes first, unless the points spent already say another.
    pub skills: Option<String>,
    /// What the champion has piled up over the match, by the name its sheet gives it.
    pub counters: BTreeMap<String, f64>,
}

impl Seat {
    pub fn of(champion: &str) -> Seat {
        Seat {
            champion: Some(champion.to_string()),
            ..Seat::default()
        }
    }

    pub fn at(champion: &str, lane: Lane) -> Seat {
        Seat {
            lane: Some(lane),
            ..Seat::of(champion)
        }
    }
}

/// A match as it is known now. The default is the screen before a match: minute 0, nobody known.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Match {
    pub minute: f64,
    pub me: Seat,
    /// Up to four; missing ones are unknown players.
    pub allies: Vec<Seat>,
    /// Up to five; missing ones are unknown players.
    pub enemies: Vec<Seat>,
    /// My gold not spent yet. Without it, what my earnings leave after my items.
    pub gold: Option<f64>,
    /// Towers destroyed, both sides. Without it, as many as usual by this minute.
    pub towers_down: Option<u32>,
    pub in_base: bool,
    /// Minute of my last purchase.
    pub last_purchase: Option<f64>,
    /// `Answer::previous` of the last answer, handed back as it came.
    pub previous: Option<Previous>,
}
