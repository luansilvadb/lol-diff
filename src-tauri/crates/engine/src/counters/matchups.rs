//! For the champion detail page: who it does well against and who does well against it.

use serde::Serialize;

use super::reasons::tens;
use crate::draft::{meeting, Meeting};
use crate::{Db, Evidence};

/// One opponent, and what changes when the two meet.
#[derive(Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Matchup {
    pub id: String,
    /// More gold at 14 minutes than the two of them usually make, below zero for less.
    pub gold: f64,
    pub measured: Evidence,
}

/// Only what real matches prove: both are empty in the lanes where who faces whom changes nothing
/// beyond the margin.
#[derive(Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Matchups {
    pub strong: Vec<Matchup>,
    pub weak: Vec<Matchup>,
}

/// Of each side.
const SHOWN: usize = 8;

fn told((id, met): &(String, Meeting)) -> Matchup {
    let measured = Evidence { matches: met.matches, margin: tens(met.margin) };
    Matchup { id: id.clone(), gold: tens(met.gold), measured }
}

/// In the lane asked for; without one, in the one the champion is played in most.
pub fn champion_matchups(db: &Db, id: &str, role: Option<&str>) -> Matchups {
    let home = || db.champion(id)?.positions.first().map(String::as_str);
    let Some(lane) = role.or_else(home).and_then(|lane| db.matchups().lanes.get(lane)) else { return Matchups::default() };
    let others = lane.matches.keys().filter(|other| db.champion(other).is_some());
    let faced = others.filter_map(|other| Some((other.clone(), meeting(lane, id, other).filter(Meeting::is_proven)?)));
    let (mut strong, mut weak): (Vec<_>, Vec<_>) = faced.partition(|(_, met)| met.gold > 0.0);
    for side in [&mut strong, &mut weak] {
        side.sort_by(|a, b| b.1.gold.abs().total_cmp(&a.1.gold.abs()));
        side.truncate(SHOWN);
    }
    Matchups { strong: strong.iter().map(told).collect(), weak: weak.iter().map(told).collect() }
}
