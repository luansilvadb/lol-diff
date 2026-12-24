//! Counter-pick recommendations for a role: the lane matchup (or blind-pick safety), the team,
//! the champion pool and the player's own results with each candidate.

use std::collections::HashSet;

use gamedata::Champion;

use super::blind_score::blind_score;
use super::matchup::{matchup, sum_deltas};
use super::team_fit::{enemy_team_fit, pool_bonus, team_needs};
use crate::history::counter_nudge;
use crate::js::{descending, max, min, truthy};
use crate::{CounterPick, CounterRequest, Db, EngineError, Field, JsMap, LearningEntry, Names, Overrides, Pool, Reason};

// The request resolved against the database, shared by every candidate.
struct Draft<'a> {
    role: Option<&'a str>,
    enemy_id: Option<&'a str>,
    enemy: Option<&'a Champion>,
    allies: Vec<&'a Champion>,
    // The enemies other than the lane opponent.
    others: Vec<&'a Champion>,
    exclude: HashSet<&'a str>,
    pickable: Option<Vec<f64>>,
    overrides: Option<&'a Overrides>,
    history: Option<&'a [Option<LearningEntry>]>,
    pool: Option<&'a Pool>,
    mastery: Option<&'a JsMap<Option<f64>>>,
}

// A list that defaults to empty only when the property is absent.
fn names<'a>(field: &'a Field<Names>, what: &'static str) -> Result<&'a [Option<String>], EngineError> {
    match field {
        Field::Absent => Ok(&[]),
        Field::Null => Err(EngineError::MissingValue(what)),
        Field::Value(names) => Ok(names),
    }
}

fn draft<'a>(db: &'a Db, req: &'a CounterRequest, no_overrides: &'a Overrides) -> Result<Draft<'a>, EngineError> {
    let known = |id: &String| db.champion(id);
    let enemy_id = req.enemy_id.value().map(String::as_str);
    let allies = names(&req.ally_ids, "allyIds")?.iter().flatten().filter_map(known).collect();
    let others = names(&req.enemy_ids, "enemyIds")?
        .iter()
        .filter(|id| id.as_deref() != enemy_id)
        .filter_map(|id| id.as_ref().and_then(known))
        .collect();
    let overrides = match &req.overrides {
        Field::Absent => Some(no_overrides),
        Field::Null => None,
        Field::Value(overrides) => Some(overrides),
    };
    let pickable = req.pickable_ids.value().filter(|keys| !keys.is_empty());
    Ok(Draft {
        role: req.role.value().map(String::as_str),
        enemy_id,
        enemy: enemy_id.filter(|id| !id.is_empty()).and_then(|id| db.champion(id)),
        allies,
        others,
        exclude: req.exclude_ids.value().into_iter().flatten().flatten().map(String::as_str).collect(),
        pickable: pickable.map(|keys| keys.iter().copied().flatten().collect()),
        overrides,
        history: req.history.value().map(Vec::as_slice),
        pool: req.pool.value(),
        mastery: req.mastery.value(),
    })
}

fn is_candidate(c: &Champion, draft: &Draft) -> bool {
    if draft.exclude.contains(c.id.as_str()) || draft.enemy.is_some_and(|e| e.id == c.id) {
        return false;
    }
    if draft.pickable.as_ref().is_some_and(|keys| !keys.contains(&f64::from(c.key))) {
        return false;
    }
    draft.role.filter(|role| !role.is_empty()).is_none_or(|role| c.positions.iter().any(|p| p == role))
}

fn history_reasons(draft: &Draft, champion_id: &str) -> Result<Vec<Reason>, EngineError> {
    let nudge = counter_nudge(draft.history, champion_id, draft.enemy_id)?;
    let reason = nudge.filter(|n| truthy(n.delta)).map(|n| {
        let games = [("wins", f64::from(n.record.wins).into()), ("games", f64::from(n.record.games).into())];
        Reason::with(n.delta, "counter.history", games)
    });
    Ok(reason.into_iter().collect())
}

fn score_candidate(c: &Champion, draft: &Draft) -> Result<CounterPick, EngineError> {
    let base = match draft.enemy {
        Some(enemy) => matchup(c, enemy, draft.role, draft.overrides)?,
        None => blind_score(c, draft.overrides)?,
    };
    let mut extra = team_needs(c, &draft.allies);
    extra.extend(enemy_team_fit(c, &draft.others, draft.overrides)?);
    extra.extend(pool_bonus(c, draft.role, draft.pool, draft.mastery));
    extra.extend(history_reasons(draft, &c.id)?);
    let score = max(0.0, min(100.0, base.score + sum_deltas(&extra)));
    let mut reasons = base.reasons;
    reasons.extend(extra);
    reasons.sort_by(|a, b| descending(a.delta.unwrap_or(0.0), b.delta.unwrap_or(0.0)));
    Ok(CounterPick { id: c.id.clone(), score, reasons })
}

// Where `slice(0, limit)` ends: 15 when absent, null is 0, a negative one counts from the end.
fn cut(limit: &Field<f64>, len: usize) -> usize {
    let limit = match limit {
        Field::Absent => 15.0,
        Field::Null => 0.0,
        Field::Value(limit) => limit.trunc(),
    };
    let end = if limit < 0.0 { len as f64 + limit } else { limit };
    // `as` saturates: below zero and NaN are 0.
    (end as usize).min(len)
}

pub fn suggest_counters(db: &Db, req: &CounterRequest) -> Result<Vec<CounterPick>, EngineError> {
    let no_overrides = Overrides::default();
    let draft = draft(db, req, &no_overrides)?;
    let candidates = db.champions().iter().filter(|c| is_candidate(c, &draft));
    let mut results = candidates.map(|c| score_candidate(c, &draft)).collect::<Result<Vec<_>, _>>()?;
    results.sort_by(|a, b| descending(a.score, b.score));
    results.truncate(cut(&req.limit, results.len()));
    Ok(results)
}
