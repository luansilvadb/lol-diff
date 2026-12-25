//! The build adapted to a running match: the player's role, the lane opponent and the finished
//! boots that take the place of the recommended pair.

use super::match_request::{MatchEnemy, MatchRequest};
use crate::{is_finished_boots, recommend_build, Build, BuildRequest, Db, EngineError, Field, ItemIds, JsMap, LearningEntry};

pub struct MatchBuild {
    pub role: Option<String>,
    // The lane opponent, by its place among the enemies.
    pub opponent: Option<usize>,
    // The items of a build the player holds, finished boots included.
    pub owned: Vec<u32>,
    pub build: Build,
    // The buy order with the boots the player already finished in place of the recommended pair.
    pub full_ids: Vec<u32>,
}

/// The position the client assigned, else the champion's most played one.
fn my_role(db: &Db, request: &MatchRequest) -> Option<String> {
    let me = &request.me;
    if let Some(position) = me.position.as_ref().filter(|position| !position.is_empty()) {
        return Some(position.clone());
    }
    match me.champion_id.as_deref().and_then(|id| db.champion(id)) {
        Some(champion) => champion.positions.first().cloned(),
        None => Some("MIDDLE".to_string()),
    }
}

/// The enemy in the player's position, else one that plays it.
fn lane_opponent(db: &Db, enemies: &[MatchEnemy], role: &str) -> Option<usize> {
    let plays = |enemy: &MatchEnemy| {
        let champion = enemy.champion_id.as_deref().and_then(|id| db.champion(id));
        champion.is_some_and(|champion| champion.positions.iter().any(|p| p == role))
    };
    let by_position = enemies.iter().position(|enemy| enemy.position.as_deref() == Some(role));
    by_position.or_else(|| enemies.iter().position(plays))
}

// The items held that are part of a build: consumables and trinkets are not, and an id the
// database does not know cannot be shown.
fn bought(db: &Db, items: &ItemIds) -> Vec<u32> {
    let kept = items.iter().filter_map(|&id| db.item_of(id));
    kept.filter(|item| !matches!(item.category.as_str(), "consumable" | "trinket")).map(|item| item.id).collect()
}

// Finished boots the game does not list: their id when known, else the recommended pair.
fn hidden_finished(db: &Db, request: &MatchRequest, build: &Build) -> Option<u32> {
    let hidden = request.me.hidden_boots.as_ref().filter(|hidden| hidden.finished == Field::Value(true))?;
    match hidden.id.value() {
        Some(&id) if is_finished_boots(db, id) => Some(id as u32),
        _ => build.boots.as_ref().map(|boots| boots.id),
    }
}

fn by_champion<'a, T>(entries: impl Iterator<Item = (&'a Option<String>, T)>) -> JsMap<Option<T>> {
    entries.map(|(id, value)| (id.clone().unwrap_or_default(), Some(value))).collect()
}

fn build_request(
    db: &Db, request: &MatchRequest, history: &[Option<LearningEntry>], role: Option<&str>, opponent: Option<&MatchEnemy>,
) -> BuildRequest {
    let me = &request.me;
    let enemies = &request.enemies;
    let items = |list: &ItemIds| bought(db, list).into_iter().map(|id| Some(f64::from(id))).collect::<ItemIds>();
    let allies = request.allies.iter().filter(|ally| ally.name != me.name);
    BuildRequest {
        champion_id: me.champion_id.clone().unwrap_or_default(),
        enemy_id: Field::from(opponent.and_then(|enemy| enemy.champion_id.clone())),
        enemy_ids: Field::Value(enemies.iter().map(|enemy| enemy.champion_id.clone()).collect()),
        role: role.map_or(Field::Absent, |role| Field::Value(role.to_string())),
        enemy_items: Field::Value(by_champion(enemies.iter().map(|e| (&e.champion_id, items(&e.items))))),
        enemy_stats: Field::Value(by_champion(enemies.iter().map(|e| (&e.champion_id, e.scores.clone().unwrap_or_default())))),
        enemy_levels: Field::Value(enemies.iter().map(|e| (e.champion_id.clone().unwrap_or_default(), e.level)).collect()),
        ally_items: Field::Value(by_champion(allies.map(|a| (&a.champion_id, items(&a.items))))),
        owned_items: Field::Value(me.items.clone()),
        hidden_boots: Field::from(me.hidden_boots.clone()),
        gold: Field::Value(request.build_gold),
        history: Field::Value(history.to_vec()),
    }
}

pub fn match_build(db: &Db, request: &MatchRequest, history: &[Option<LearningEntry>]) -> Result<MatchBuild, EngineError> {
    let role = my_role(db, request);
    let opponent = role.as_deref().and_then(|role| lane_opponent(db, &request.enemies, role));
    let asked = build_request(db, request, history, role.as_deref(), opponent.and_then(|at| request.enemies.get(at)));
    let build = recommend_build(db, &asked)?;
    let mut owned = bought(db, &request.me.items);
    let finished = owned.iter().copied().find(|&id| is_finished_boots(db, f64::from(id)));
    let boots = finished.or_else(|| hidden_finished(db, request, &build));
    let recommended = build.boots.as_ref().map(|boots| boots.id);
    let swap = |&id: &u32| match boots {
        Some(owned) if recommended == Some(id) => owned,
        _ => id,
    };
    let full_ids = build.order.iter().map(swap).collect();
    // Boots in the slot the game does not report count as owned too (shown ticked).
    if let Some(boots) = boots.filter(|boots| !owned.contains(boots)) {
        owned.push(boots);
    }
    Ok(MatchBuild { role, opponent, owned, build, full_ids })
}
