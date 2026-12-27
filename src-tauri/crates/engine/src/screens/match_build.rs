//! The build adapted to a running match: the player's role, the lane opponent and what is held.

use super::match_request::{MatchEnemy, MatchRequest};
use crate::builds::Setup;
use crate::plan::{boots_wait, is_any_boots, put, Inventory, Plan};
use crate::{Build, BuildRequest, Db, EngineError, ItemIds};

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
        self.boots_wait && is_any_boots(db, id)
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

/// `plan`: what to bring and buy, as far as it is worked out.
pub fn match_build(db: &Db, request: &MatchRequest, plan: &Plan) -> Result<MatchBuild, EngineError> {
    let role = request.my_role(db);
    let opponent = role.as_deref().and_then(|role| lane_opponent(db, &request.enemies, role));
    let me = &request.me;
    let asked = BuildRequest {
        champion_id: me.champion_id.clone().unwrap_or_default(),
        enemy_id: opponent.and_then(|at| request.enemies.get(at)?.champion_id.clone()),
        role: role.clone(),
    };
    let mut build = Setup::of(db, &asked)?.build();
    let boots_wait = boots_wait(db, request);
    let held = Inventory { items: &me.items, gold: request.build_gold, hidden: me.hidden_boots.as_ref(), boots_wait };
    put(db, &mut build, plan, Some(&held))?;
    let mut owned = bought(db, &me.items);
    // Boots in the slot the game does not report count as owned too (shown ticked).
    let ticked = build.order.iter().filter(|id| !plan.order.contains(id));
    let hidden: Vec<u32> = ticked.copied().filter(|id| !owned.contains(id)).collect();
    owned.extend(hidden);
    Ok(MatchBuild { role, opponent, owned, full_ids: build.order.clone(), build, boots_wait })
}
