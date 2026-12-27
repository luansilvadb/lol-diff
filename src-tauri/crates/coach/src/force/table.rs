//! The list as it is kept and goes into the database.

use std::collections::BTreeMap;

use advisor::Lane;
use serde::{Deserialize, Serialize};

/// The list kept with the code, as it goes into the database (`gamedata::FORCE_FILE`).
pub const KEPT: &str = include_str!("../../data/force.json");

/// Everything in fights won in 100 over the usual pick of the lane, the mean of its champions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Force {
    /// The patch of the sheets it was worked out from.
    pub patch: String,
    /// Fights simulated.
    pub fights: u64,
    /// The moments looked at.
    pub minutes: Vec<u32>,
    /// By `lane_key`.
    pub lanes: BTreeMap<String, OfLane>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfLane {
    /// Real matches that had no part in it bear the list out (`check`).
    pub proven: bool,
    pub champions: BTreeMap<String, Own>,
}

/// Each number comes with half the width of the interval that holds it 19 times in 20, whatever
/// matches are drawn. It says nothing of how right the simulator is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    /// The moments count the same.
    pub mean: f64,
    pub margin: f64,
    /// `[mean, margin]` at each of `minutes`.
    pub moments: Vec<[f64; 2]>,
    /// Of the `faced` champions of the lane it met there, those it does better against than the
    /// usual pick does.
    pub beats: u32,
    pub faced: u32,
    pub fights: u32,
}

/// How a lane is called in the file.
pub fn lane_key(lane: Lane) -> &'static str {
    match lane {
        Lane::Top => "top",
        Lane::Jungle => "jungle",
        Lane::Middle => "middle",
        Lane::Bottom => "bottom",
        Lane::Support => "support",
    }
}
