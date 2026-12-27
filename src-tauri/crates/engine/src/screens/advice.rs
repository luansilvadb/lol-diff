//! The item the summary suggests and the two other options beside it.

use serde::Serialize;

use super::match_build::MatchBuild;
use super::match_request::MatchMe;
use super::options::{missing, option_for, reasons_for, ItemOption};
use crate::{Db, EngineError};

const OTHERS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum AdviceState {
    Starters,
    Item,
    Done,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Advice {
    pub state: AdviceState,
    pub main: Option<ItemOption>,
    pub others: Vec<ItemOption>,
}

fn suggested(db: &Db, me: &MatchMe, model: &MatchBuild) -> Option<ItemOption> {
    let next = model.build.next.value().filter(|next| db.item(next.id).is_some())?;
    let buy = next.buy.clone().filter(|buy| buy.id != next.id);
    let why = reasons_for(db, &model.build, next.id);
    Some(ItemOption {
        id: next.id,
        cost: next.cost,
        missing: missing(next.cost, me.gold),
        buy,
        reasons: why.reasons,
        stats: why.stats,
    })
}

/// `starting`: nothing bought yet, so the starting items are the suggestion.
pub fn advice(db: &Db, me: &MatchMe, model: &MatchBuild, starting: bool) -> Result<Advice, EngineError> {
    let known = |id: &u32| !model.owned.contains(id) && db.item(*id).is_some() && !model.is_unsold(db, *id);
    let pending: Vec<u32> = model.full_ids.iter().copied().filter(|id| known(id)).collect();
    let options = |ids: &[u32]| {
        ids.iter().take(OTHERS).map(|&id| option_for(db, me, &model.build, id)).collect::<Result<Vec<_>, _>>()
    };
    if starting {
        return Ok(Advice { state: AdviceState::Starters, main: None, others: options(&pending)? });
    }
    let main = suggested(db, me, model);
    let chosen = main.as_ref().map(|main| main.id);
    let later: Vec<u32> = pending.into_iter().filter(|&id| Some(id) != chosen).collect();
    let situational = model.build.situational.iter().map(|entry| entry.id);
    let fitting: Vec<u32> = situational.filter(|id| known(id) && !model.full_ids.contains(id)).collect();
    // Done: only the situational items are left to think about.
    let candidates = match main {
        Some(_) => vec![later.first(), fitting.first(), later.get(1), fitting.get(1)],
        None => vec![fitting.first(), fitting.get(1)],
    };
    let mut others: Vec<u32> = Vec::new();
    for &id in candidates.into_iter().flatten() {
        if Some(id) != chosen && !others.contains(&id) {
            others.push(id);
        }
    }
    let state = if main.is_some() { AdviceState::Item } else { AdviceState::Done };
    Ok(Advice { state, others: options(&others)?, main })
}
