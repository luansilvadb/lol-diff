//! For the champion detail page: who it does well against and who does well against it.

use coach::counters::{counters, Versus};
use coach::Lane;
use serde::Serialize;

use crate::Db;

#[derive(Debug, Default, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Matchups {
    pub strong: Vec<String>,
    pub weak: Vec<String>,
}

/// Of each side.
const SHOWN: usize = 8;

/// In the lane asked for; without one, in the one the champion is played in most.
pub fn champion_matchups(db: &Db, id: &str, role: Option<&str>) -> Matchups {
    let Some(table) = db.draft() else { return Matchups::default() };
    let Some(lane) = role.and_then(Lane::from_role).or_else(|| table.main_lane(id)) else { return Matchups::default() };
    let faced = counters(table, id, lane);
    let known = |one: &&Versus| db.champion(&one.champion).is_some();
    let ids = |of: &mut dyn Iterator<Item = &Versus>| {
        of.filter(known).take(SHOWN).map(|one| one.champion.clone()).collect()
    };
    Matchups {
        strong: ids(&mut faced.iter().take_while(|one| one.seconds() > 0.0)),
        weak: ids(&mut faced.iter().rev().take_while(|one| one.seconds() < 0.0)),
    }
}
