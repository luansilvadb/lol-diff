//! What each champion really wins, by some of the matches that were played.

use std::collections::BTreeMap;

use crate::draft::measure::{plain, Played};
use crate::draft::{Damage, Measured};
use crate::known::LANES;

use super::super::table::lane_key;

/// By lane and champion, wins in 100 over the usual pick of the lane.
pub type Real = BTreeMap<String, BTreeMap<String, Measured>>;

/// In so many patches a match comes to weigh half as much, as in the table of strength.
const HALF_LIFE: f64 = 6.0;

pub fn real(played: &[&Played], damage: Damage) -> Real {
    let table = plain(played, damage, HALF_LIFE);
    let lanes = LANES.into_iter().map(|lane| {
        let all = table.lane(lane).champions.iter();
        let won = all.map(|(id, own)| (id.clone(), own.wins)).collect();
        (lane_key(lane).to_string(), won)
    });
    lanes.collect()
}
