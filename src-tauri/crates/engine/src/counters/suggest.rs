//! Every champion for a lane in this draft, best first.

use std::collections::HashSet;

use gamedata::Champion;

use super::reasons::{reasons, tens, tenth};
use crate::draft::Draft;
use crate::js::descending;
use crate::{CounterPick, Db, Evidence, Pool, Reason};

/// Wins in 100 a champion of the player's pool is taken to bring. Nobody measured it: it only has to
/// put whom the player chose ahead of champions about as good. What they usually play, and how well,
/// counts for nothing: it says who they are, and not who is good in this draft.
const IN_POOL: f64 = 1.0;

/// A draft, and whom its player may pick or asked for.
#[derive(Clone, Debug, Default)]
pub struct CounterQuery<'a> {
    pub draft: Draft,
    /// Champion keys the client lets the player pick; empty: any.
    pub pickable: &'a [Option<f64>],
    pub pool: Option<&'a Pool>,
}

/// Champions of the player's pool for the lane, whether or not others play them there.
fn pool<'a>(query: &'a CounterQuery) -> impl Iterator<Item = &'a str> {
    let listed = query.pool.and_then(|pool| pool.get(&query.draft.lane)).and_then(Option::as_ref);
    listed.into_iter().flatten().flatten().map(String::as_str)
}

fn scored(db: &Db, query: &CounterQuery, me: &Champion) -> CounterPick {
    let note = query.draft.note(db, db.matchups(), &me.id);
    let given = if pool(query).any(|id| id == me.id) { IN_POOL } else { 0.0 };
    let mut all: Vec<Reason> = reasons(&note, query.draft.facing.as_deref());
    all.extend((given > 0.0).then(|| Reason::new(given, "reason.inPool")));
    all.sort_by(|a, b| descending(a.delta.unwrap_or(0.0), b.delta.unwrap_or(0.0)));
    let measured = note.against.map(|(met, _)| Evidence { matches: met.matches, margin: tens(met.margin) });
    CounterPick { id: me.id.clone(), score: tenth(note.wins() + given), measured, reasons: all }
}

// Whoever is played in the lane, new ones too, and the player's own. To have been met there is not
// enough: among so many matches everybody was.
fn candidates<'a>(db: &'a Db, query: &'a CounterQuery) -> impl Iterator<Item = &'a Champion> {
    let lane = &query.draft.lane;
    let plays = db.champions().iter().filter(move |one| one.positions.contains(lane) || db.is_played(&one.id, lane));
    let ids = plays.map(|champion| champion.id.as_str()).chain(pool(query));
    let mut seen = HashSet::new();
    ids.filter(move |id| seen.insert(*id)).filter_map(|id| db.champion(id))
}

/// Everyone who may still be picked for the lane.
pub fn suggest_counters(db: &Db, query: &CounterQuery) -> Vec<CounterPick> {
    let pickable = |key: u32| query.pickable.is_empty() || query.pickable.contains(&Some(f64::from(key)));
    let free = |champion: &&Champion| query.draft.is_free(&champion.id) && pickable(champion.key);
    let mut picks: Vec<CounterPick> = candidates(db, query).filter(free).map(|champion| scored(db, query, champion)).collect();
    let lane = db.matchups().lanes.get(&query.draft.lane);
    let matches = |pick: &CounterPick| lane.and_then(|lane| lane.matches.get(&pick.id)).copied().unwrap_or(0);
    // As good as another, the one more at home in the lane comes first.
    picks.sort_by(|a, b| descending(a.score, b.score).then_with(|| matches(b).cmp(&matches(a))));
    picks
}

/// One champion, whether or not it is among the suggestions. None for one the database lacks.
pub fn pick_of(db: &Db, query: &CounterQuery, id: &str) -> Option<CounterPick> {
    db.champion(id).map(|champion| scored(db, query, champion))
}
