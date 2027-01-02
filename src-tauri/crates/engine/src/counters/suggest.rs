//! Every champion for a lane in this draft, best first.

use std::collections::HashSet;

use gamedata::Champion;

use super::personal::{personal, pool};
use super::reasons::{reasons, tens, tenth};
use crate::draft::Draft;
use crate::js::descending;
use crate::{CounterPick, Db, EngineError, Evidence, JsMap, LearningEntry, Pool, Reason};

/// A draft, and what is known of whoever picks.
#[derive(Clone, Debug, Default)]
pub struct CounterQuery<'a> {
    pub draft: Draft,
    /// Champion keys the client lets the player pick; empty: any.
    pub pickable: &'a [Option<f64>],
    pub pool: Option<&'a Pool>,
    pub mastery: Option<&'a JsMap<Option<f64>>>,
    pub history: &'a [Option<LearningEntry>],
}

fn scored(db: &Db, query: &CounterQuery, me: &Champion) -> Result<CounterPick, EngineError> {
    let note = query.draft.note(db, db.matchups(), &me.id);
    let own = personal(query, me)?;
    let given: f64 = own.iter().filter_map(|reason| reason.delta).sum();
    let mut all: Vec<Reason> = reasons(&note, query.draft.facing.as_deref());
    all.extend(own);
    all.sort_by(|a, b| descending(a.delta.unwrap_or(0.0), b.delta.unwrap_or(0.0)));
    let measured = note.against.map(|(met, _)| Evidence { matches: met.matches, margin: tens(met.margin) });
    Ok(CounterPick { id: me.id.clone(), score: tenth(note.wins() + given), measured, reasons: all })
}

// Whoever is met in the lane, whoever the game says plays it, new ones too, and the player's own.
fn candidates<'a>(db: &'a Db, query: &'a CounterQuery) -> impl Iterator<Item = &'a Champion> {
    let lane = &query.draft.lane;
    let met = db.matchups().lanes.get(lane).into_iter().flat_map(|lane| lane.matches.keys());
    let plays = db.champions().iter().filter(move |champion| champion.positions.contains(lane));
    let ids = met.map(String::as_str).chain(plays.map(|champion| champion.id.as_str())).chain(pool(query));
    let mut seen = HashSet::new();
    ids.filter(move |id| seen.insert(*id)).filter_map(|id| db.champion(id))
}

/// Everyone who may still be picked for the lane.
pub fn suggest_counters(db: &Db, query: &CounterQuery) -> Result<Vec<CounterPick>, EngineError> {
    let pickable = |key: u32| query.pickable.is_empty() || query.pickable.contains(&Some(f64::from(key)));
    let free = |champion: &&Champion| query.draft.is_free(&champion.id) && pickable(champion.key);
    let picks = candidates(db, query).filter(free).map(|champion| scored(db, query, champion));
    let mut picks = picks.collect::<Result<Vec<_>, _>>()?;
    let lane = db.matchups().lanes.get(&query.draft.lane);
    let matches = |pick: &CounterPick| lane.and_then(|lane| lane.matches.get(&pick.id)).copied().unwrap_or(0);
    // As good as another, the one more at home in the lane comes first.
    picks.sort_by(|a, b| descending(a.score, b.score).then_with(|| matches(b).cmp(&matches(a))));
    Ok(picks)
}

/// One champion, whether or not it is among the suggestions. None for one the database lacks.
pub fn pick_of(db: &Db, query: &CounterQuery, id: &str) -> Result<Option<CounterPick>, EngineError> {
    db.champion(id).map(|champion| scored(db, query, champion)).transpose()
}
