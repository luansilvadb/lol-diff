//! Everything the match screens and the widget show about a running match, worked out together.

use serde::Serialize;

use super::advice::{advice, Advice};
use super::buy_list::{buy_steps, BuyStep};
use super::match_build::match_build;
use super::match_request::{MatchMe, MatchRequest};
use super::options::{option_for, ItemOption};
use super::progress::Worked;
use crate::attributes::ItemNumbers;
use crate::js::or_zero;
use crate::live::NextSkill;
use crate::plan::Plan;
use crate::{next_skill, Build, Db, EngineError};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MatchAnswer {
    #[cfg_attr(test, ts(type = "Role"))]
    pub role: Option<String>,
    // The lane opponent, by its place among the enemies.
    pub opponent: Option<usize>,
    pub owned: Vec<u32>,
    pub build: Build,
    pub full_ids: Vec<u32>,
    // The ability to level next.
    pub next_skill: Option<NextSkill>,
    // Nothing bought yet (a trinket does not count): time for the starting items.
    pub starting: bool,
    pub starters_cost: f64,
    pub advice: Advice,
    pub steps: Vec<BuyStep>,
    pub situational: Vec<ItemOption>,
    pub items: Worked,
}

fn starting(db: &Db, me: &MatchMe) -> bool {
    let bought = |&id: &Option<f64>| db.item_of(id).is_some_and(|item| item.category != "trinket");
    !me.items.iter().any(bought)
}

fn starters_cost(db: &Db, build: &Build) -> f64 {
    let cost = |id: u32| db.item(id).map_or(0.0, |item| or_zero(item.gold("total")));
    build.starters.iter().fold(0.0, |sum, starter| sum + cost(starter.id) * f64::from(starter.count))
}

pub fn match_screen(db: &Db, request: &MatchRequest, plan: &Plan) -> Result<MatchAnswer, EngineError> {
    let me = &request.me;
    let model = match_build(db, request, plan)?;
    let starting = starting(db, me);
    let shown = model.build.situational.iter().filter(|entry| db.item(entry.id).is_some());
    let situational = shown.map(|entry| option_for(db, me, &model.build, entry.id)).collect::<Result<_, _>>()?;
    Ok(MatchAnswer {
        next_skill: next_skill(&model.build.skills, me.level, me.abilities.as_ref()),
        starting,
        starters_cost: starters_cost(db, &model.build),
        advice: advice(db, me, &model, starting)?,
        steps: buy_steps(db, me, &model)?,
        situational,
        items: Worked::of(Some(plan)),
        role: model.role,
        opponent: model.opponent,
        owned: model.owned,
        full_ids: model.full_ids,
        build: model.build,
    })
}
