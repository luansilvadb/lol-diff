//! Every champion for a lane in this draft, best first.

use std::collections::HashSet;

use coach::draft::{Draft, Note, Strength};
use coach::Lane;
use gamedata::Champion;

use super::personal::{personal, pool};
use super::reasons::{reasons, tenth};
use crate::js::descending;
use crate::{CounterPick, Db, EngineError, Evidence, JsMap, LearningEntry, Pool, Reason};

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

/// Without a table everybody counts as the usual pick of the lane.
struct Notes<'a> {
    db: &'a Db,
    table: &'a Strength,
}

impl Notes<'_> {
    fn of(&self, draft: &Draft, id: &str) -> Note {
        self.table.note(draft, id, &|id| self.db.damage(id))
    }
}

fn scored(notes: &Notes, query: &CounterQuery, me: &Champion) -> Result<CounterPick, EngineError> {
    let note = notes.of(&query.draft, &me.id);
    let own = personal(query, me)?;
    let given: f64 = own.iter().filter_map(|reason| reason.delta).sum();
    let mut all: Vec<Reason> = reasons(&note);
    all.extend(own);
    all.sort_by(|a, b| descending(a.delta.unwrap_or(0.0), b.delta.unwrap_or(0.0)));
    let measured = note.own.map(|own| Evidence { matches: own.matches, margin: tenth(own.wins.margin) });
    Ok(CounterPick { id: me.id.clone(), score: tenth(note.wins + given), measured, reasons: all })
}

// Whoever is met in the lane, whoever the game says plays it, new ones too, and the player's own.
fn candidates<'a>(db: &'a Db, table: &'a Strength, query: &CounterQuery<'a>) -> impl Iterator<Item = &'a Champion> {
    let lane = Lane::from_role(query.role).unwrap_or_default();
    let met = table.lane(lane).champions.keys().map(String::as_str);
    let role = query.role;
    let plays = db.champions().iter().filter(move |champion| champion.positions.iter().any(|one| one == role));
    let mut seen = HashSet::new();
    let ids = met.chain(plays.map(|champion| champion.id.as_str())).chain(pool(query));
    ids.filter(move |id| seen.insert(*id)).filter_map(|id| db.champion(id))
}

/// Everyone who may still be picked for the lane.
pub fn suggest_counters(db: &Db, query: &CounterQuery) -> Result<Vec<CounterPick>, EngineError> {
    let none = Strength::default();
    let table = db.strength().unwrap_or(&none);
    let notes = Notes { db, table };
    let pickable = |key: u32| query.pickable.is_empty() || query.pickable.contains(&Some(f64::from(key)));
    let free = |champion: &&Champion| query.draft.is_free(&champion.id) && pickable(champion.key);
    let picks = candidates(db, table, query).filter(free).map(|champion| scored(&notes, query, champion));
    let mut picks = picks.collect::<Result<Vec<_>, _>>()?;
    let matches = |pick: &CounterPick| pick.measured.as_ref().map_or(0, |measured| measured.matches);
    // As good as another, the one more is known of comes first.
    picks.sort_by(|a, b| descending(a.score, b.score).then_with(|| matches(b).cmp(&matches(a))));
    Ok(picks)
}

/// One champion, whether or not it is among the suggestions. None for one the database lacks.
pub fn pick_of(db: &Db, query: &CounterQuery, id: &str) -> Result<Option<CounterPick>, EngineError> {
    let none = Strength::default();
    let notes = Notes { db, table: db.strength().unwrap_or(&none) };
    db.champion(id).map(|champion| scored(&notes, query, champion)).transpose()
}
