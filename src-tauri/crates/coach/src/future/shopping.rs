//! What someone goes on to buy, given what they already hold.

use advisor::{Catalog, Kind, Player};

/// With this share of an item's price already in its parts, it is what they are building now.
const STARTED: f64 = 0.3;

fn is_boots(catalog: &Catalog, id: u32) -> bool {
    catalog
        .get(id)
        .is_some_and(|i| matches!(i.kind, Kind::Boots | Kind::BootsUpgrade))
}

/// The share of `id`'s price that the parts held cover, each copy used once.
fn covered(catalog: &Catalog, id: u32, held: &mut Vec<u32>) -> f64 {
    let Some(item) = catalog.get(id) else {
        return 0.0;
    };
    let mut gold = 0.0;
    for &part in &item.from {
        if let Some(at) = held.iter().position(|&h| h == part) {
            held.swap_remove(at);
            gold += catalog.price(part);
        } else {
            gold += covered(catalog, part, held) * catalog.price(part);
        }
    }
    gold / item.price.max(1.0)
}

/// The usual order without what is done or cannot be held any more, and with what they have
/// already started on ahead of the rest, whether it is usual or not.
pub(crate) fn remaining(catalog: &Catalog, player: &Player, usual: &[u32]) -> Vec<u32> {
    let ids: Vec<u32> = player.owned.iter().map(|o| o.id).collect();
    let share = |id: u32| covered(catalog, id, &mut ids.clone());
    let shod = ids.iter().any(|&id| is_boots(catalog, id));
    let mut kept: Vec<u32> = ids
        .iter()
        .copied()
        .filter(|&id| {
            catalog.get(id).is_some_and(|item| {
                matches!(
                    item.kind,
                    Kind::Finished | Kind::Boots | Kind::BootsUpgrade | Kind::Transformed
                )
            })
        })
        .collect();
    let mut order = Vec::new();
    let mut add = |id: u32| {
        let mut all = kept.clone();
        all.push(id);
        if !ids.contains(&id) && !(shod && is_boots(catalog, id)) && catalog.legal(&all) {
            kept.push(id);
            order.push(id);
        }
    };
    let mut started: Vec<(f64, u32)> = usual
        .iter()
        .map(|&id| (share(id), id))
        .filter(|(share, _)| *share >= STARTED)
        .collect();
    if started.is_empty() {
        let other = catalog
            .iter()
            .filter(|i| i.kind == Kind::Finished && (player.ranged || !i.ranged_only))
            .map(|item| (share(item.id), item.id))
            // Half of an unusual item says it is meant; less than that fits too many of them.
            .filter(|(share, _)| *share >= 0.5)
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        started.extend(other);
    }
    started.sort_by(|a, b| b.0.total_cmp(&a.0));
    started.iter().for_each(|&(_, id)| add(id));
    usual.iter().for_each(|&id| add(id));
    order
}
