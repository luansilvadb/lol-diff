//! What is known of the player: the champion pool, mastery and results with each champion.

use gamedata::Champion;

use super::reasons::tenth;
use super::suggest::CounterQuery;
use crate::history::counter_nudge;
use crate::js::{min, or_zero, round};
use crate::{EngineError, Reason};

/// Wins in 100 a champion of the player's pool is taken to bring. Nobody measured it: it only has
/// to put what the player knows ahead of champions about as good.
const IN_POOL: f64 = 1.0;
/// The most that mastery brings.
const MASTERED: f64 = 0.75;
/// Points of `counter_nudge` that make a win in 100: as many as the pool used to give.
const POINTS: f64 = 8.0;
/// The most that all of it may bring or take: what two champions of a lane usually differ by. A
/// pick that is clearly worse in real matches stays so, whoever plays it.
const MOST: f64 = 1.5;

fn is_in_pool(query: &CounterQuery, id: &str) -> bool {
    let listed = query.pool.and_then(|pool| pool.get(&query.draft.lane)).and_then(Option::as_ref);
    listed.is_some_and(|ids| ids.iter().flatten().any(|one| one == id))
}

fn mastery(query: &CounterQuery, me: &Champion) -> Option<Reason> {
    let points = query.mastery.and_then(|m| m.get(&me.key.to_string())).copied().flatten().map_or(0.0, or_zero);
    let delta = min(MASTERED, 0.25 + 0.5 * (points / 10000.0).log10());
    (points >= 20000.0).then(|| Reason::with(delta, "reason.mastery", [("n", round(points / 1000.0).into())]))
}

fn results(query: &CounterQuery, id: &str) -> Result<Option<Reason>, EngineError> {
    let nudge = counter_nudge(Some(query.history), id, query.draft.facing.as_deref())?;
    Ok(nudge.map(|nudge| {
        let games = [("wins", f64::from(nudge.record.wins).into()), ("games", f64::from(nudge.record.games).into())];
        Reason::with(nudge.delta / POINTS, "counter.history", games)
    }))
}

/// Each with what it brings in wins in 100, all of them within `MOST`.
pub(super) fn personal(query: &CounterQuery, me: &Champion) -> Result<Vec<Reason>, EngineError> {
    let pool = is_in_pool(query, &me.id).then(|| Reason::new(IN_POOL, "reason.inPool"));
    let mut all: Vec<Reason> = [pool, mastery(query, me), results(query, &me.id)?].into_iter().flatten().collect();
    let sum: f64 = all.iter().filter_map(|reason| reason.delta).sum();
    let share = (MOST / sum.abs()).min(1.0);
    for reason in &mut all {
        reason.delta = reason.delta.map(|delta| tenth(delta * share));
    }
    all.retain(|reason| reason.delta != Some(0.0));
    Ok(all)
}

/// Champions of the player's pool for the lane, whether or not others play them there.
pub(super) fn pool<'a>(query: &'a CounterQuery) -> impl Iterator<Item = &'a str> {
    let listed = query.pool.and_then(|pool| pool.get(&query.draft.lane)).and_then(Option::as_ref);
    listed.into_iter().flatten().flatten().map(String::as_str)
}
