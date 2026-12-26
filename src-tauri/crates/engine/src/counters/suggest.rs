//! Every champion for a lane in this draft, best first.

use coach::draft::{Draft, Note};
use gamedata::Champion;

use super::personal::{personal, pool};
use super::reasons::{points, reasons};
use crate::js::descending;
use crate::{CounterPick, Db, EngineError, JsMap, LearningEntry, Pool, Reason};

/// A draft, and what is known of whoever picks.
#[derive(Clone, Debug, Default)]
pub struct CounterQuery<'a> {
    pub draft: Draft,
    pub role: &'a str,
    /// The enemy of the player's lane, whose games count in the player's results.
    pub opponent: Option<&'a str>,
    /// Champion keys the client lets the player pick; empty: any.
    pub pickable: &'a [Option<f64>],
    pub pool: Option<&'a Pool>,
    pub mastery: Option<&'a JsMap<Option<f64>>>,
    pub history: &'a [Option<LearningEntry>],
}

/// The points of the usual pick of the lane, for a player nothing is known of.
const USUAL: f64 = 50.0;

fn scored(query: &CounterQuery, me: &Champion, note: Option<&Note>) -> Result<CounterPick, EngineError> {
    let own = personal(query, me)?;
    let given: f64 = own.iter().filter_map(|reason| reason.delta).sum();
    let score = USUAL + note.map_or(0.0, |note| points(note.seconds)) + given;
    let mut all: Vec<Reason> = note.map(reasons).unwrap_or_default();
    all.extend(own);
    all.sort_by(|a, b| descending(a.delta.unwrap_or(0.0), b.delta.unwrap_or(0.0)));
    Ok(CounterPick { id: me.id.clone(), score: score.round().clamp(0.0, 100.0), reasons: all })
}

// Without the table of pairs nobody knows better than who plays the lane.
fn without_table<'a>(db: &'a Db, query: &CounterQuery) -> impl Iterator<Item = &'a Champion> {
    let role = query.role.to_string();
    db.champions().iter().filter(move |champion| champion.positions.contains(&role))
}

/// Everyone who may still be picked: who is played in the lane, and the player's own pool for it.
pub fn suggest_counters(db: &Db, query: &CounterQuery) -> Result<Vec<CounterPick>, EngineError> {
    let mut all: Vec<(&Champion, Option<Note>)> = match db.draft() {
        Some(table) => {
            let mut notes = table.notes(&query.draft);
            let played: Vec<String> = notes.iter().map(|note| note.champion.clone()).collect();
            let own = pool(query).filter(|id| !played.iter().any(|one| one == id));
            notes.extend(own.filter_map(|id| table.note(&query.draft, id)));
            let known = notes.into_iter().filter_map(|note| Some((db.champion(&note.champion)?, Some(note))));
            known.collect()
        }
        None => without_table(db, query).map(|champion| (champion, None)).collect(),
    };
    let pickable = |key: u32| query.pickable.is_empty() || query.pickable.contains(&Some(f64::from(key)));
    all.retain(|(champion, _)| query.draft.is_free(&champion.id) && pickable(champion.key));
    let picks = all.iter().map(|(champion, note)| scored(query, champion, note.as_ref()));
    let mut picks = picks.collect::<Result<Vec<_>, _>>()?;
    // The same points: the better of the two in the fights stays before the other.
    picks.sort_by(|a, b| descending(a.score, b.score));
    Ok(picks)
}

/// One champion, whether or not it is among the suggestions. None for one nobody can simulate.
pub fn pick_of(db: &Db, query: &CounterQuery, id: &str) -> Result<Option<CounterPick>, EngineError> {
    let Some(champion) = db.champion(id) else { return Ok(None) };
    let note = db.draft().and_then(|table| table.note(&query.draft, id));
    if note.is_none() && db.draft().is_some() {
        return Ok(None);
    }
    scored(query, champion, note.as_ref()).map(Some)
}
