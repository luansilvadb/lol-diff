//! The player's win record with a champion and the counter-pick nudge it gives.

use serde::Serialize;

use crate::js::round;
use crate::{EngineError, Field, LearningEntry};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WinRecord {
    pub wins: u32,
    pub games: u32,
}

/// The player's record with a champion: overall and against one enemy.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Record {
    pub wins: u32,
    pub games: u32,
    pub vs: WinRecord,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Nudge {
    pub delta: f64,
    pub record: Record,
}

pub(crate) fn entries(history: Option<&[Option<LearningEntry>]>) -> impl Iterator<Item = Result<&LearningEntry, EngineError>> {
    history.unwrap_or_default().iter().map(|g| g.as_ref().ok_or(EngineError::MissingValue("a history entry")))
}

fn count(games: &[&LearningEntry]) -> WinRecord {
    let wins = games.iter().filter(|g| g.win == Field::Value(true)).count();
    WinRecord { wins: wins as u32, games: games.len() as u32 }
}

pub fn champion_record(
    history: Option<&[Option<LearningEntry>]>,
    champion_id: &str,
    enemy_id: Option<&str>,
) -> Result<Record, EngineError> {
    let mut games = Vec::new();
    for g in entries(history) {
        let g = g?;
        if g.champion_id.value().is_some_and(|id| id == champion_id) && g.win.value().is_some() {
            games.push(g);
        }
    }
    let against = enemy_id.filter(|id| !id.is_empty());
    let vs: Vec<&LearningEntry> = match against {
        Some(id) => games.iter().copied().filter(|g| g.opponent_id.value().is_some_and(|o| o == id)).collect(),
        None => Vec::new(),
    };
    let all = count(&games);
    Ok(Record { wins: all.wins, games: all.games, vs: count(&vs) })
}

/// Counter-pick nudge from the player's results: winrate with the champion (and against this
/// lane opponent), shrunk towards 50% for small samples. `delta` is a score delta.
pub fn counter_nudge(
    history: Option<&[Option<LearningEntry>]>,
    champion_id: &str,
    enemy_id: Option<&str>,
) -> Result<Option<Nudge>, EngineError> {
    let record = champion_record(history, champion_id, enemy_id)?;
    if record.games == 0 {
        return Ok(None);
    }
    let balance = |wins: u32, games: u32| f64::from(wins) - (f64::from(games) - f64::from(wins));
    let all = balance(record.wins, record.games) / (f64::from(record.games) + 3.0);
    let vs = if record.vs.games > 0 {
        balance(record.vs.wins, record.vs.games) / (f64::from(record.vs.games) + 2.0)
    } else {
        0.0
    };
    Ok(Some(Nudge { delta: round(8.0 * all + 10.0 * vs), record }))
}
