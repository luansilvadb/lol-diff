//! For the champion detail page: who it does well against and who does well against it.

use coach::counters::{counters, Versus};
use coach::Lane;
use serde::Serialize;

use super::reasons::tens;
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

fn told(one: &Versus) -> Matchup {
    let measured = Evidence { matches: one.met.matches, margin: tens(one.met.gold.margin) };
    Matchup { id: one.champion.clone(), gold: tens(one.met.gold.worth), measured }
}

/// In the lane asked for; without one, in the one the champion is played in most.
pub fn champion_matchups(db: &Db, id: &str, role: Option<&str>) -> Matchups {
    let Some(table) = db.strength() else { return Matchups::default() };
    let Some(lane) = role.and_then(Lane::from_role).or_else(|| table.main_lane(id)) else { return Matchups::default() };
    let mut faced = counters(table, id, lane);
    faced.retain(|one| db.champion(&one.champion).is_some());
    let ahead = |one: &&Versus| one.met.gold.worth > 0.0;
    Matchups {
        strong: faced.iter().filter(ahead).take(SHOWN).map(told).collect(),
        weak: faced.iter().rev().filter(|one| !ahead(one)).take(SHOWN).map(told).collect(),
    }
}
