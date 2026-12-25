//! The player's inventory against an item's recipe tree.

use serde::Serialize;

use crate::attributes::ItemNumbers;
use crate::{Db, EngineError};

// Rune-granted Slightly Magical Boots count as plain Boots when planning purchases.
const ALIASES: &[(f64, f64)] = &[(2422.0, 1001.0)];
// Boots the shop does not sell, so the database lacks them: Symbiotic Soles and its upgrades
// (Synchronized Souls, Forever Forward), Mobility Boots, Ghostcrawlers.
const UNLISTED_BOOTS: [f64; 5] = [3005.0, 3010.0, 3013.0, 3117.0, 3176.0];
const TRINKETS: [f64; 5] = [3330.0, 3340.0, 3363.0, 3364.0, 3513.0];
// A real recipe is a few parts deep; one that never ends would overflow the stack.
const MAX_DEPTH: u32 = 64;

/// Finished boots in the inventory, wherever they sit (the boots slot too). Riot does not tag
/// every upgrade as boots (Gunmetal Greaves), so anything built from a pair of boots counts.
pub fn is_finished_boots(db: &Db, id: f64) -> bool {
    if UNLISTED_BOOTS.contains(&id) {
        return true;
    }
    let Some(item) = db.item_of(Some(id)) else { return false };
    matches!(item.category.as_str(), "boots" | "boots-upgrade")
        || item.from.iter().any(|&part| db.item(part).is_some_and(|part| part.category == "boots"))
}

/// Every id `is_finished_boots` says yes to: the app follows the running match, and so the boots
/// slot the game does not report, without asking the engine at each poll.
pub fn finished_boots(db: &Db) -> Vec<u32> {
    let unlisted = UNLISTED_BOOTS.iter().map(|&id| id as u32);
    let listed = db.items().iter().map(|item| item.id).filter(|&id| is_finished_boots(db, f64::from(id)));
    unlisted.chain(listed).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlanNode {
    pub id: u32,
    pub owned: bool,
    // Gold still needed for this node.
    pub cost: f64,
    pub children: Vec<PlanNode>,
}

fn walk(db: &Db, id: u32, top: bool, depth: u32, inventory: &mut Vec<Option<f64>>) -> Result<PlanNode, EngineError> {
    if !top {
        if let Some(at) = inventory.iter().position(|&held| held == Some(f64::from(id))) {
            inventory.remove(at);
            return Ok(PlanNode { id, owned: true, cost: 0.0, children: Vec::new() });
        }
    }
    if depth > MAX_DEPTH {
        return Err(EngineError::RecipeTooDeep(id));
    }
    let item = db.item(id).ok_or(EngineError::UnknownItem(id))?;
    let mut children = Vec::new();
    for &part in item.from.iter().filter(|&&part| db.item(part).is_some()) {
        children.push(walk(db, part, false, depth + 1, inventory)?);
    }
    let own = item.gold(if children.is_empty() { "total" } else { "base" });
    let cost = own + children.iter().fold(0.0, |s, child| s + child.cost);
    Ok(PlanNode { id, owned: false, cost, children })
}

/// The recipe tree of `id` against the inventory: owned parts are used up (each once) and
/// cost nothing.
pub fn plan_item(db: &Db, id: u32, owned: &[Option<f64>]) -> Result<PlanNode, EngineError> {
    let alias = |&held: &Option<f64>| {
        let plain = ALIASES.iter().find(|(from, _)| held == Some(*from)).map(|&(_, to)| to);
        plain.or(held)
    };
    let mut inventory: Vec<Option<f64>> = owned.iter().map(alias).collect();
    walk(db, id, true, 0, &mut inventory)
}

/// Inventory slots taken (the trinket slot and sellable consumables aside; items the database
/// does not know still take a slot).
pub fn slots_taken(db: &Db, owned: &[Option<f64>]) -> usize {
    let takes_slot = |&&id: &&Option<f64>| {
        let category = db.item_of(id).map(|item| item.category.as_str());
        !id.is_some_and(|id| TRINKETS.contains(&id)) && !matches!(category, Some("trinket" | "consumable"))
    };
    owned.iter().filter(takes_slot).count()
}
