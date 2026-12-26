//! What is known of the player: the champion pool, mastery and results with each champion.

use gamedata::Champion;

use super::suggest::CounterQuery;
use crate::history::counter_nudge;
use crate::js::{min, or_zero, round, truthy};
use crate::{EngineError, Reason};

fn is_in_pool(query: &CounterQuery, id: &str) -> bool {
    let listed = query.pool.and_then(|pool| pool.get(query.role)).and_then(Option::as_ref);
    listed.is_some_and(|ids| ids.iter().flatten().any(|one| one == id))
}

fn mastery(query: &CounterQuery, me: &Champion) -> Option<Reason> {
    let points = query.mastery.and_then(|m| m.get(&me.key.to_string())).copied().flatten().map_or(0.0, or_zero);
    let delta = min(6.0, round((points / 10000.0).log10() * 4.0) + 2.0);
    (points >= 20000.0).then(|| Reason::with(delta, "reason.mastery", [("n", round(points / 1000.0).into())]))
}

fn results(query: &CounterQuery, id: &str) -> Result<Option<Reason>, EngineError> {
    let nudge = counter_nudge(Some(query.history), id, query.opponent)?;
    Ok(nudge.filter(|nudge| truthy(nudge.delta)).map(|nudge| {
        let games = [("wins", f64::from(nudge.record.wins).into()), ("games", f64::from(nudge.record.games).into())];
        Reason::with(nudge.delta, "counter.history", games)
    }))
}

pub(super) fn personal(query: &CounterQuery, me: &Champion) -> Result<Vec<Reason>, EngineError> {
    let pool = is_in_pool(query, &me.id).then(|| Reason::new(8.0, "reason.inPool"));
    Ok([pool, mastery(query, me), results(query, &me.id)?].into_iter().flatten().collect())
}

/// Champions of the player's pool for the lane, whether or not others play them there.
pub(super) fn pool<'a>(query: &CounterQuery<'a>) -> impl Iterator<Item = &'a str> {
    let listed = query.pool.and_then(|pool| pool.get(query.role)).and_then(Option::as_ref);
    listed.into_iter().flatten().flatten().map(String::as_str)
}
