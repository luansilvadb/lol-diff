//! The table itself.

use std::collections::BTreeMap;

use advisor::{Deadly, Lane};
use serde::{Deserialize, Serialize};

use crate::tested::Tested;

/// The usual choices of a champion in a lane.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Build {
    /// What it starts the match with.
    pub start: Vec<u32>,
    /// Finished items and boots, in order.
    pub order: Vec<u32>,
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
    /// The key each ability point goes to, from the first level to the last. Empty in a table older
    /// than this.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub skills: String,
    /// Other orders worth as much, within what can be told.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ties: Vec<Tied>,
}

/// An order as good as the one of the build.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tied {
    pub order: Vec<u32>,
    /// How often it is the one bought; what all leave is left to the order of the build.
    pub share: f64,
}

/// One of the champions that stand for a whole lane.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Extra {
    pub champion: String,
    /// Share of the lane's games played by champions closest to this one.
    pub share: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Typical {
    /// The patch of the sheets it was worked out from.
    pub patch: String,
    /// A few champions that stand for everyone who plays the lane.
    pub cast: BTreeMap<String, Vec<Extra>>,
    /// By champion id, then by lane.
    pub builds: BTreeMap<String, BTreeMap<String, Build>>,
    /// Ranks of Q, W, E and R by champion id, from level 1 up. Working them out takes a few
    /// fights, far more than putting a champion on the field.
    pub ranks: BTreeMap<String, Vec<[u8; 4]>>,
    /// How deadly fights are by the simulator the table was made with. `None` in a table older
    /// than this.
    #[serde(default)]
    pub deadly: Option<Deadly>,
    /// What real players have tried with each champion: the builds here keep to it, and so does
    /// whatever is recommended with this table. `None` in a table older than this: anything goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tested: Option<Tested>,
}

/// The name `gamedata::ROLES` gives a lane.
pub(crate) fn lane_name(lane: Lane) -> &'static str {
    match lane {
        Lane::Top => "TOP",
        Lane::Jungle => "JUNGLE",
        Lane::Middle => "MIDDLE",
        Lane::Bottom => "BOTTOM",
        Lane::Support => "SUPPORT",
    }
}

impl Build {
    /// The order of someone `part` (0..1) of the way through all who play the champion.
    pub fn order_at(&self, part: f64) -> &[u32] {
        let mut left = part;
        let found = self.ties.iter().find(|tied| {
            left -= tied.share;
            left < 0.0
        });
        found.map_or(&self.order, |tied| &tied.order)
    }
}

impl Typical {
    /// What this champion buys in this very lane.
    pub(crate) fn own(&self, champion: &str, lane: Lane) -> Option<&Build> {
        self.builds.get(champion)?.get(lane_name(lane))
    }

    /// What this champion usually buys here; in a lane it is never seen in, what it buys
    /// elsewhere.
    pub fn build(&self, champion: &str, lane: Lane) -> Option<&Build> {
        let lanes = self.builds.get(champion)?;
        lanes.get(lane_name(lane)).or_else(|| lanes.values().next())
    }

    pub(crate) fn ranks(&self, champion: &str, level: u8) -> Option<[u8; 4]> {
        let ranks = self.ranks.get(champion)?;
        ranks
            .get(usize::from(level.saturating_sub(1)))
            .or(ranks.last())
            .copied()
    }

    pub fn cast(&self, lane: Lane) -> &[Extra] {
        self.cast.get(lane_name(lane)).map_or(&[], Vec::as_slice)
    }
}
