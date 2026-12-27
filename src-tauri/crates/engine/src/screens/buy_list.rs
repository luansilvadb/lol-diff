//! The whole buy order with what is already bought, each pending item's parts and the gold it
//! still takes.

use serde::Serialize;

use super::match_build::MatchBuild;
use super::match_request::MatchMe;
use super::options::{option_for, reasons_for};
use crate::{plan_item, Db, EngineError, Field, TextKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum StepState {
    Owned,
    Next,
    Later,
    // Boots that the game does not sell yet, whatever the gold: a rune brings the first pair.
    Waiting,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct StepPart {
    pub id: u32,
    pub owned: bool,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct BuyStep {
    pub id: u32,
    pub state: StepState,
    pub cost: f64,
    pub missing: f64,
    pub parts: Vec<StepPart>,
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub reasons: Vec<TextKey>,
    pub stats: Vec<String>,
}

// Boots in the slot the game does not report are a part of the boots still to buy.
fn hidden_part(me: &MatchMe) -> Option<f64> {
    let hidden = me.hidden_boots.as_ref()?;
    hidden.id.value().copied().filter(|&id| id != 0.0)
}

fn pending(db: &Db, me: &MatchMe, model: &MatchBuild, id: u32) -> Result<BuyStep, EngineError> {
    let build = &model.build;
    let option = option_for(db, me, build, id)?;
    let mut inventory = me.items.clone();
    if build.boots.as_ref().is_some_and(|boots| boots.id == id) {
        inventory.extend(hidden_part(me).map(Some));
    }
    let plan = plan_item(db, id, &inventory)?;
    let next = matches!(&build.next, Field::Value(next) if next.id == id);
    let state = match model.is_unsold(db, id) {
        true => StepState::Waiting,
        false if next => StepState::Next,
        false => StepState::Later,
    };
    Ok(BuyStep {
        id,
        state,
        cost: option.cost,
        missing: option.missing,
        parts: plan.children.iter().map(|part| StepPart { id: part.id, owned: part.owned }).collect(),
        reasons: option.reasons,
        stats: option.stats,
    })
}

pub fn buy_steps(db: &Db, me: &MatchMe, model: &MatchBuild) -> Result<Vec<BuyStep>, EngineError> {
    let step = |id: u32| {
        if !model.owned.contains(&id) {
            return pending(db, me, model, id);
        }
        let why = reasons_for(db, &model.build, id);
        let (cost, missing, parts) = (0.0, 0.0, Vec::new());
        Ok(BuyStep { id, state: StepState::Owned, cost, missing, parts, reasons: why.reasons, stats: why.stats })
    };
    model.full_ids.iter().copied().filter(|&id| db.item(id).is_some()).map(step).collect()
}
