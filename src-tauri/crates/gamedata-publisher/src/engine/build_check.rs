//! The build of one champion, role and lane enemy, as the champion page has it at once, and what
//! makes it broken.

use ::engine::plan::{lane_question, usual};
use ::engine::screens::{champion_page, ChampionRequest};
use ::engine::{Build, Db, EngineError};

pub(super) fn build(db: &Db, champion: &str, role: Option<&str>, enemy: Option<&str>) -> Result<Build, EngineError> {
    let request = ChampionRequest {
        champion_id: champion.to_string(),
        role: role.map(String::from),
        enemy_id: enemy.map(String::from),
        enemy_ids: enemy.map(String::from).into_iter().collect(),
        overrides: Default::default(),
        pages: Default::default(),
    };
    let plan = db.book().map(|book| usual(db, book, &lane_question(db, &request)));
    let setup = champion_page(db, &request, plan.as_ref())?.setup;
    let refused = setup.kit_error.unwrap_or_else(|| EngineError::UnknownChampion(champion.to_string()));
    setup.kit.map(|kit| kit.build).ok_or(refused)
}

pub(super) fn problem_of(db: &Db, build: &Build) -> Option<String> {
    if build.core.is_empty() || build.full.is_empty() {
        return Some("empty build".into());
    }
    let starters = build.starters.iter().map(|item| item.id);
    let listed = build.core.iter().chain(&build.later).chain(&build.situational).map(|item| item.id);
    let boots = build.boots.iter().flat_map(|boots| std::iter::once(boots.id).chain(boots.upgrade));
    let path = build.full.iter().chain(&build.order).copied();
    let mut named = starters.chain(listed).chain(boots).chain(path);
    named.find(|&id| db.item(id).is_none()).map(|id| format!("item {id} is not in the database"))
}
