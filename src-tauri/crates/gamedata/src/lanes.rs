//! What was counted from real matches and goes with the database: what each champion starts from in
//! each lane (lanes.json) and who does well against whom (matchups.json).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{OrderedMap, Role};

pub const LANES_FILE: &str = "lanes.json";
pub const MATCHUPS_FILE: &str = "matchups.json";
/// The engine recommends nothing without these: a database that lacks one is not taken.
pub const ENGINE_FILES: [&str; 2] = [LANES_FILE, MATCHUPS_FILE];

/// % of the buyers from which an item is one the champion goes for. A new one enters with it: the
/// match has to ask for it.
pub const LEAST_SHARE: f64 = 3.0;

/// Items with the % of the players who buy each.
pub type Shares = Vec<(u32, f64)>;

/// What a champion brings to a lane, and the items its builds start from there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaneStart {
    /// The six runes, the keystone first and the two of the second tree last.
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
    /// The ability of each level, a letter a level.
    pub skills: String,
    /// The starting item.
    pub start: u32,
    pub boots: Shares,
    /// How many finished items come before the boots.
    pub boots_after: usize,
    /// For the first finished item, and for those after it.
    pub first: Shares,
    pub later: Shares,
}

/// By champion, the lanes it is played in, the most usual first.
pub type Lanes = BTreeMap<String, OrderedMap<LaneStart>>;

/// A number counted from matches, and half the width of the interval that holds the truth 19 times
/// in 20.
pub type Counted = [f64; 2];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LaneMatchups {
    /// By champion, the matches it was met in.
    pub matches: BTreeMap<String, u32>,
    /// Wins in 100 that go with each 100 gold of a matchup. None in the lanes where who faces whom
    /// was not seen to change who wins.
    pub worth: Option<Counted>,
    /// Under the first of the two by name and from its side: matches, and the gold at 14 minutes
    /// beyond what both usually have, with its margin.
    pub met: BTreeMap<String, BTreeMap<String, (u32, i32, i32)>>,
}

pub const KINDS: usize = 8;
/// What a champion is, as the game itself tells: magic damage, mage, assassin, support, toughness,
/// control, mobility and healing.
pub type Kind = [f64; KINDS];

/// What any two champions change in who wins, in wins in 100. Learned from 250 thousand matches with
/// the strength of each champion taken off, and proven on others.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Crosses {
    /// What is usual in each lane: a champion counts by what it has more or less than it.
    pub usual: BTreeMap<Role, Kind>,
    /// A kind against another, and beside another.
    pub against: [Kind; KINDS],
    pub beside: [Kind; KINDS],
    /// What each champion was seen to do against and beside each kind, beyond what others like it do.
    /// A new one has none.
    pub own: BTreeMap<String, [Kind; 2]>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Matchups {
    /// Wins in 100 a team has less for dealing only one type of damage, beyond what `crosses` tells.
    pub physical: Counted,
    pub magic: Counted,
    // Databases published before it lack it.
    #[serde(default)]
    pub crosses: Crosses,
    pub lanes: BTreeMap<Role, LaneMatchups>,
}
