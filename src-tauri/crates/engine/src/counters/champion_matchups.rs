//! For the champion detail page: who it beats and who beats it.

use serde::Serialize;

use super::counter_list::counter_list;
use super::matchup::matchup;
use crate::js::descending;
use crate::knowledge::COUNTERS;
use crate::{Db, EngineError, JsMap, Overrides};

#[derive(Debug, Default, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Matchups {
    pub strong: Vec<String>,
    pub weak: Vec<String>,
}

// The enemies whose list names `id`, curated entries first in their order, then the player's.
fn beaten_by(db: &Db, id: &str, overrides: &Overrides) -> Result<Vec<String>, EngineError> {
    let curated = COUNTERS.iter().map(|(enemy, list)| {
        (enemy.to_string(), Some(list.contains(&id)))
    });
    let own = overrides.iter().map(|(enemy, list)| {
        (enemy.to_string(), list.as_ref().map(|list| list.iter().any(|c| c.as_deref() == Some(id))))
    });
    let merged: JsMap<Option<bool>> = curated.chain(own).collect();
    let mut beaten = Vec::new();
    for (enemy, names_it) in merged.iter() {
        if names_it.ok_or(EngineError::MissingValue("a counter list"))? && db.champion(enemy).is_some() {
            beaten.push(enemy.to_string());
        }
    }
    Ok(beaten)
}

pub fn champion_matchups(db: &Db, id: &str, overrides: &Overrides) -> Result<Matchups, EngineError> {
    let Some(me) = db.champion(id) else { return Ok(Matchups::default()) };
    let known = counter_list(id, Some(overrides))?.into_iter().flatten();
    let mut weak: Vec<String> = known.filter(|x| db.champion(x).is_some()).map(str::to_string).collect();
    let mut strong = beaten_by(db, id, overrides)?;
    let role = me.positions.first().map(String::as_str);
    let peers = db.champions().iter().filter(|c| c.id != id && c.positions.iter().any(|p| me.positions.contains(p)));
    let mut scored = Vec::new();
    for enemy in peers {
        scored.push((enemy.id.as_str(), matchup(me, enemy, role, Some(overrides))?.score));
    }
    scored.sort_by(|a, b| descending(a.1, b.1));
    fill(&mut strong, &weak, scored.iter().map(|s| s.0));
    fill(&mut weak, &strong, scored.iter().rev().map(|s| s.0));
    strong.truncate(8);
    weak.truncate(8);
    Ok(Matchups { strong, weak })
}

// Completes `list` up to 8 with candidates that are on neither side yet.
fn fill<'a>(list: &mut Vec<String>, other: &[String], candidates: impl Iterator<Item = &'a str>) {
    for id in candidates {
        if list.len() >= 8 {
            break;
        }
        if !list.iter().chain(other).any(|seen| seen == id) {
            list.push(id.to_string());
        }
    }
}
