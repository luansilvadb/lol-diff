//! What matches already played say of each champion in each lane: how much more it wins than the
//! usual pick, how much more gold it has at 14 minutes, and what two lane opponents change for each
//! other. `coach strength` counts it all (`measure`): nothing here is simulated or written by hand.

use std::collections::BTreeMap;

use advisor::Lane;
use gamedata::DamageType;
use serde::{Deserialize, Serialize};

use crate::known::LANES;

/// The table kept with the code, as it goes into the database (`gamedata::STRENGTH_FILE`).
pub const KEPT: &str = include_str!("../../data/strength.json");

/// A number counted from matches, and half the width of the interval that holds the truth 19 times
/// in 20.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f64; 2]", into = "[f64; 2]")]
pub struct Measured {
    pub worth: f64,
    pub margin: f64,
}

impl From<[f64; 2]> for Measured {
    fn from([worth, margin]: [f64; 2]) -> Measured {
        Measured { worth, margin }
    }
}

impl From<Measured> for [f64; 2] {
    fn from(one: Measured) -> [f64; 2] {
        [one.worth, one.margin]
    }
}

impl Measured {
    /// Of figures that come one a match.
    pub(super) fn mean(all: impl Iterator<Item = f64>) -> Measured {
        let all: Vec<f64> = all.collect();
        let count = all.len().max(1) as f64;
        let worth = all.iter().sum::<f64>() / count;
        let spread: f64 = all.iter().map(|one| (one - worth).powi(2)).sum();
        Measured {
            worth,
            margin: 1.96 * spread.sqrt() / count,
        }
    }

    /// More than chance alone would give.
    pub fn is_proven(&self) -> bool {
        self.worth.abs() > self.margin
    }
}

/// A champion in a lane it was met in often enough.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Own {
    pub matches: u32,
    /// Wins in 100 over the usual pick of the lane.
    pub wins: Measured,
    /// Gold over the usual pick of the lane, at 14 minutes.
    pub gold: Measured,
}

/// Two lane opponents: the gold left over at 14 minutes after what each of them usually has.
/// Written as three numbers: there are thousands of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "(u32, i32, i32)", into = "(u32, i32, i32)")]
pub struct Pair {
    pub matches: u32,
    pub gold: Measured,
}

impl From<(u32, i32, i32)> for Pair {
    fn from((matches, worth, margin): (u32, i32, i32)) -> Pair {
        let gold = Measured::from([worth, margin].map(f64::from));
        Pair { matches, gold }
    }
}

impl From<Pair> for (u32, i32, i32) {
    fn from(one: Pair) -> (u32, i32, i32) {
        let whole = |gold: f64| gold.round() as i32;
        (one.matches, whole(one.gold.worth), whole(one.gold.margin))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pairs {
    /// Wins in 100 that go with each 100 gold left over. None where matches never seen do not bear
    /// it out: who faces whom then changes the gold of the lane, and not who wins.
    pub worth: Option<Measured>,
    /// Under the first of the two by name, and from its side.
    pub met: BTreeMap<String, BTreeMap<String, Pair>>,
}

impl Pairs {
    /// The two as `me` sees them.
    pub fn between(&self, me: &str, other: &str) -> Option<Pair> {
        let (first, second) = if me < other { (me, other) } else { (other, me) };
        let mut pair = *self.met.get(first)?.get(second)?;
        if first != me {
            pair.gold.worth = -pair.gold.worth;
        }
        Some(pair)
    }

    /// What the gold left over brings, in wins in 100.
    pub fn wins(&self, gold: f64) -> Option<f64> {
        Some(self.worth?.worth * gold / 100.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OfLane {
    /// Wins in 100 that go with each 100 gold ahead in this lane at 14 minutes.
    pub lead: Measured,
    pub champions: BTreeMap<String, Own>,
    /// None where matches never seen do not bear out that who faces whom changes anything.
    pub pairs: Option<Pairs>,
}

/// What a team is short of when all who deal its damage deal one type of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Counted {
    pub matches: u32,
    pub wins: Measured,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Strength {
    /// Matches counted of each patch, the oldest first.
    pub patches: Vec<(String, u32)>,
    /// In so many patches a match comes to weigh half as much.
    pub half_life: f64,
    pub physical: Counted,
    pub magic: Counted,
    /// Top, jungle, middle, bottom and support.
    pub lanes: [OfLane; 5],
}

impl Strength {
    pub fn lane(&self, lane: Lane) -> &OfLane {
        lane.of(&self.lanes)
    }

    pub fn own(&self, champion: &str, lane: Lane) -> Option<&Own> {
        self.lane(lane).champions.get(champion)
    }

    /// The lane a champion is met in most. None for one met too little everywhere.
    pub fn main_lane(&self, champion: &str) -> Option<Lane> {
        let met = |lane: Lane| Some((lane, self.own(champion, lane)?.matches));
        let all = LANES.into_iter().filter_map(met);
        all.max_by_key(|(_, matches)| *matches)
            .map(|(lane, _)| lane)
    }

    /// Wins in 100 a team loses for dealing only this type of damage. None when it is not proven.
    pub fn one_type(&self, damage: DamageType) -> Option<f64> {
        let counted = match damage {
            DamageType::Ad => self.physical,
            DamageType::Ap => self.magic,
        };
        counted.wins.is_proven().then_some(counted.wins.worth)
    }
}
