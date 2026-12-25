//! The build adapted to a running match: the player's role, the lane opponent and what is held.

use super::match_request::{MatchEnemy, MatchRequest};
use crate::builds::Setup;
use crate::plan::{put, Inventory, Plan};
use crate::{Build, BuildRequest, Db, EngineError, Field, ItemIds, JsMap};

pub struct MatchBuild {
    pub role: Option<String>,
    // The lane opponent, by its place among the enemies.
    pub opponent: Option<usize>,
    // The items of a build the player holds, finished boots included.
    pub owned: Vec<u32>,
    pub build: Build,
    // The whole buy order, what is held first.
    pub full_ids: Vec<u32>,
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

fn by_champion<'a, T>(entries: impl Iterator<Item = (&'a Option<String>, T)>) -> JsMap<Option<T>> {
    entries.map(|(id, value)| (id.clone().unwrap_or_default(), Some(value))).collect()
}

fn build_request(db: &Db, request: &MatchRequest, role: Option<&str>, opponent: Option<&MatchEnemy>) -> BuildRequest {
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
        ..BuildRequest::default()
    }
}

/// `plan`: what to buy, as far as it is worked out.
pub fn match_build(db: &Db, request: &MatchRequest, plan: &Plan) -> Result<MatchBuild, EngineError> {
    let role = request.my_role(db);
    let opponent = role.as_deref().and_then(|role| lane_opponent(db, &request.enemies, role));
    let asked = build_request(db, request, role.as_deref(), opponent.and_then(|at| request.enemies.get(at)));
    let mut build = Setup::of(db, &asked)?.build(db, &asked)?;
    let me = &request.me;
    let held = Inventory { items: &me.items, gold: request.build_gold, hidden: me.hidden_boots.as_ref() };
    put(db, &mut build, plan, Some(&held))?;
    let mut owned = bought(db, &me.items);
    // Boots in the slot the game does not report count as owned too (shown ticked).
    let ticked = build.order.iter().filter(|id| !plan.order.contains(id));
    let hidden: Vec<u32> = ticked.copied().filter(|id| !owned.contains(id)).collect();
    owned.extend(hidden);
    Ok(MatchBuild { role, opponent, owned, full_ids: build.order.clone(), build })
}
