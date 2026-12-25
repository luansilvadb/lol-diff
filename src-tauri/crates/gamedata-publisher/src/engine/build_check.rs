//! The build of one champion, role and lane enemy: what makes it broken, and its main items.

use ::engine::{recommend_build, Build, BuildRequest, Db, EngineError, Field};

use super::guarded;

pub(super) fn build(db: &Db, champion: &str, role: Option<&str>, enemy: Option<&str>) -> Result<Build, EngineError> {
    let request = BuildRequest {
        champion_id: champion.to_string(),
        role: role.map_or(Field::Absent, |role| Field::Value(role.to_string())),
        enemy_id: Field::from(enemy.map(String::from)),
        enemy_ids: Field::Value(enemy.into_iter().map(|id| Some(id.to_string())).collect()),
        ..BuildRequest::default()
    };
    recommend_build(db, &request)
}

/// The three core items, in any order.
pub(super) fn main_build(build: &Build) -> Vec<u32> {
    let mut ids: Vec<u32> = build.core.iter().map(|item| item.id).collect();
    ids.sort_unstable();
    ids
}

pub(super) fn problem_of(db: &Db, build: &Build) -> Option<String> {
    if build.core.is_empty() || build.full.is_empty() {
        return Some("empty build".into());
    }
    let starters = build.starters.iter().map(|item| item.id);
    let listed = build.core.iter().chain(&build.situational).map(|item| item.id);
    let boots = build.boots.iter().flat_map(|boots| std::iter::once(boots.id).chain(boots.upgrade));
    let path = build.full.iter().chain(&build.order).copied();
    let mut named = starters.chain(listed).chain(boots).chain(path);
    named.find(|&id| db.item(id).is_none()).map(|id| format!("item {id} is not in the database"))
}

/// The main build of the published database, when it can be compared: same champion and role.
pub(super) fn published_build(db: &Db, champion: &str, role: Option<&str>, enemy: Option<&str>) -> Option<Vec<u32>> {
    let positions = &db.champion(champion)?.positions;
    if !role.map_or(positions.is_empty(), |role| positions.iter().any(|position| position == role)) {
        return None;
    }
    let enemy = enemy.filter(|id| db.champion(id).is_some());
    // A published build that cannot be made leaves nothing to compare with.
    guarded(|| build(db, champion, role, enemy)).ok().map(|built| main_build(&built))
}
