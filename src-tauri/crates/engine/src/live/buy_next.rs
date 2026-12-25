//! The player's own inventory decides the next item to buy: the buy order, the recipe tree
//! against what is owned, and the biggest part affordable right now.

use super::purchases::{is_finished_boots, plan_item, slots_taken, PlanNode};
use crate::{Boots, Db, EngineError, Field, HiddenBoots, NextPurchase, Part, Purchase};

const INVENTORY_SLOTS: i64 = 6;

/// Buy order: first item, boots, then the rest (owned items keep their place at the front).
/// The build has five items, six when the boots sit in the extra slot.
pub fn purchase_order(full: &[u32], boots: Option<&Boots>) -> Vec<u32> {
    let mut order: Vec<u32> = full.iter().copied().take(6).collect();
    if let Some(boots) = boots {
        order.insert(order.len().min(1), boots.id);
    }
    order
}

fn owned_parts(node: &PlanNode) -> i64 {
    node.children.iter().fold(0, |s, c| s + if c.owned { 1 } else { owned_parts(c) })
}

// The most expensive missing part that fits in `gold`.
fn best_part<'a>(node: &'a PlanNode, gold: f64, best: &mut Option<&'a PlanNode>) {
    for part in node.children.iter().filter(|part| !part.owned) {
        if part.cost <= gold && best.is_none_or(|best| part.cost > best.cost) {
            *best = Some(part);
        }
        best_part(part, gold, best);
    }
}

// What to buy now towards `node`: the whole item when affordable, else a missing part (None
// when even the cheapest part is too expensive).
fn buy_now(node: &PlanNode, gold: f64) -> Option<&PlanNode> {
    if node.cost <= gold {
        return Some(node);
    }
    let mut best = None;
    best_part(node, gold, &mut best);
    best
}

/// The biggest purchase towards `tree` that `gold` covers.
pub(crate) fn best_purchase(tree: &PlanNode, gold: f64) -> Option<Purchase> {
    buy_now(tree, gold).map(|node| Purchase { id: node.id, cost: node.cost })
}

/// `id` as a purchase towards `tree`: None when it is no missing part of it.
pub(crate) fn cost_within(tree: &PlanNode, id: u32) -> Option<Purchase> {
    if tree.owned {
        return None;
    }
    if tree.id == id {
        return Some(Purchase { id, cost: tree.cost });
    }
    tree.children.iter().find_map(|part| cost_within(part, id))
}

// The recipe tree of the first item of the buy order not owned yet. An item that would not fit
// the inventory (six slots full and none of its parts owned, boots as a seventh item) is
// skipped. Hidden boots (in a slot the game does not report) take no inventory slot: finished
// ones end the boots, plain ones are a part of the boots to buy.
fn next_plan(
    db: &Db,
    full: &[u32],
    boots: Option<&Boots>,
    owned: &[Option<f64>],
    hidden: Option<&HiddenBoots>,
) -> Result<Option<PlanNode>, EngineError> {
    let done = |id: f64| is_finished_boots(db, id);
    let boots_done = owned.iter().copied().flatten().any(done) || hidden.is_some_and(|h| h.finished == Field::Value(true));
    let taken = slots_taken(db, owned) as i64;
    for id in purchase_order(full, boots) {
        if owned.contains(&Some(f64::from(id))) || db.item(id).is_none() {
            continue;
        }
        let is_boots = boots.is_some_and(|boots| boots.id == id);
        if is_boots && boots_done {
            continue;
        }
        // An absent id still counts as a hidden part, unlike a null one.
        let hidden_part = match hidden.filter(|_| is_boots).map(|h| &h.id) {
            Some(Field::Value(id)) => Some(Some(*id)),
            Some(Field::Absent) => Some(None),
            Some(Field::Null) | None => None,
        };
        let mut inventory = owned.to_vec();
        inventory.extend(hidden_part);
        let plan = plan_item(db, id, &inventory)?;
        if hidden_part.is_none() && taken - owned_parts(&plan) + 1 > INVENTORY_SLOTS {
            continue;
        }
        return Ok(Some(plan));
    }
    Ok(None)
}

/// Next purchase towards a build (`full` and `boots`): the item to work towards, the part to
/// buy for it now and its direct parts (owned or not). None when there is nothing left to buy.
pub fn next_purchase(
    db: &Db,
    full: &[u32],
    boots: Option<&Boots>,
    owned: &[Option<f64>],
    gold: Option<f64>,
    hidden: Option<&HiddenBoots>,
) -> Result<Option<NextPurchase>, EngineError> {
    let Some(plan) = next_plan(db, full, boots, owned, hidden)? else { return Ok(None) };
    let buy = gold.and_then(|gold| best_purchase(&plan, gold));
    let parts = plan.children.iter().map(|c| Part { id: c.id, owned: c.owned, cost: c.cost }).collect();
    Ok(Some(NextPurchase { id: plan.id, cost: plan.cost, buy, parts, reasons: None }))
}
