//! The list of what to buy now. Asked again with more gold it is bought again from the start, so it
//! is kept in an order in which nothing on it is used up by anything else on it.

use crate::catalog::Catalog;
use crate::request::Previous;
use crate::timeline::{Bag, Owned};

/// Takes one `id` out of `from`, if there is one.
fn take(from: &mut Vec<u32>, id: u32) -> bool {
    let at = from.iter().position(|&other| other == id);
    at.map(|at| from.remove(at)).is_some()
}

/// `list`, all of it in `bag`, with `id` too. What goes into it leaves the list, and it takes the
/// place of the first of those: after a part that is alike and stays, it would use that one up.
pub(super) fn joined(catalog: &Catalog, list: &[u32], bag: &Bag, id: u32) -> Vec<u32> {
    let used = catalog.recipe(id, &bag.ids()).consumed();
    let used = used.iter().filter_map(|&at| bag.slots.get(at));
    let mut gone: Vec<u32> = used.filter(|slot| slot.new).map(|slot| slot.id).collect();
    let mut out = Vec::new();
    let mut place = None;
    for &old in list {
        if take(&mut gone, old) {
            place.get_or_insert(out.len());
        } else {
            out.push(old);
        }
    }
    out.insert(place.unwrap_or(out.len()), id);
    out
}

/// Whether what was bought of `bag` is `list` and nothing else.
pub(super) fn is_all(list: &[u32], bag: &Bag) -> bool {
    let mut bought = bag.bought();
    list.iter().all(|&id| take(&mut bought, id)) && bought.is_empty()
}

/// Whether `id` is one of `targets` or goes into one.
pub(super) fn is_for(catalog: &Catalog, targets: &[u32], id: u32) -> bool {
    let mut targets = targets.iter();
    targets.any(|&target| target == id || catalog.uses(target, id))
}

/// Whether one of `targets` still needs `id`, with `held` there already.
fn is_needed(catalog: &Catalog, targets: &[u32], held: &[u32], id: u32) -> bool {
    let mut pending = targets.iter().filter(|target| !held.contains(target));
    pending.any(|&target| {
        let node = catalog.recipe(target, held);
        let mut parts = Vec::new();
        node.parts(&mut parts);
        target == id || parts.iter().any(|part| part.id == id)
    })
}

/// What was to be bought and still is: all of it while nothing was bought since, or else what the
/// path needs besides that.
pub(crate) fn left_to_buy(catalog: &Catalog, owned: &[Owned], previous: &Previous) -> Vec<u32> {
    let mut before = previous.owned.clone();
    let mut held: Vec<u32> = owned.iter().map(|o| o.id).collect();
    let new = held.iter().copied().filter(|&id| !take(&mut before, id));
    let mut new: Vec<u32> = new.collect();
    if new.is_empty() {
        return previous.buy.clone();
    }
    let mut left = Vec::new();
    for &id in &previous.buy {
        if !take(&mut new, id) && is_needed(catalog, &previous.order, &held, id) {
            held.push(id);
            left.push(id);
        }
    }
    left
}

/// How many of the first targets of `order` the gold of `list` goes to: those on it, by themselves
/// or inside of another, and the one that its parts are for.
pub(crate) fn reached(catalog: &Catalog, order: &[u32], list: &[u32]) -> usize {
    let there = |&&id: &&u32| is_for(catalog, list, id);
    let whole = order.iter().take_while(there).count();
    let (done, _) = order.split_at(whole);
    let parts = list.iter().any(|id| !done.contains(id));
    whole + usize::from(parts)
}
