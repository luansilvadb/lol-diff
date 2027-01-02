//! The build adapted to a running match: the player's role, the lane opponent and what is held.

use super::asked::running_match;
use super::match_request::{MatchEnemy, MatchRequest};
use crate::builds::{build_of, Inventory};
use crate::live::is_finished_boots;
use crate::{Build, Db, EngineError, ItemIds};

pub struct MatchBuild {
    pub role: Option<String>,
    // The lane opponent, by its place among the enemies.
    pub opponent: Option<usize>,
    // The items of a build the player holds, finished boots included.
    pub owned: Vec<u32>,
    pub build: Build,
    // The whole buy order, what is held first.
    pub full_ids: Vec<u32>,
    // The game sells the player no boots yet: a rune brings the first pair, later on.
    pub boots_wait: bool,
}

impl MatchBuild {
    /// Whether `id` is not to be had for any gold now, and so is nothing to go for.
    pub(super) fn is_unsold(&self, db: &Db, id: u32) -> bool {
        self.boots_wait && is_finished_boots(db, f64::from(id))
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

pub fn match_build(db: &Db, request: &MatchRequest) -> Result<MatchBuild, EngineError> {
    let role = request.my_role(db);
    let opponent = role.as_deref().and_then(|role| lane_opponent(db, &request.enemies, role));
    let game = running_match(db, request, opponent);
    let parts = game.me.items.iter().map(|id| Some(f64::from(*id))).collect();
    let build = build_of(db, &game, Some(&Inventory { parts, gold: request.me.gold }))?;
    let mut owned = bought(db, &request.me.items);
    // Held all the same, and not listed as such: boots in a slot of their own, or what an item
    // turned into.
    let boots = build.boots.as_ref().filter(|boots| game.me.items.contains(&boots.id)).map(|boots| boots.id);
    let done = build.core.iter().chain(&build.later).filter(|item| item.owned == Some(true)).map(|item| item.id);
    for id in done.chain(boots) {
        if !owned.contains(&id) {
            owned.push(id);
        }
    }
    Ok(MatchBuild { role, opponent, owned, full_ids: build.order.clone(), build, boots_wait: game.boots_wait })
}
