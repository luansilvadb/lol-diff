//! When each item of an inventory was bought, where nobody was watching: items that grow are
//! worth what they had time to pile up.

use advisor::economy::income::gold_at;
use advisor::{Catalog, Kind, Lane, Owned};

use super::Item;

/// What is bought first, second, third.
fn rank(kind: Kind) -> u8 {
    match kind {
        Kind::Starter | Kind::Jungle | Kind::Support | Kind::Transformed => 0,
        Kind::Finished | Kind::Boots | Kind::BootsUpgrade => 1,
        Kind::BasicBoots | Kind::Component | Kind::Extra => 2,
    }
}

/// The minute an average player of the lane has made this much gold.
fn minute_of(lane: Lane, gold: f64, now: f64) -> f64 {
    let (mut low, mut high) = (0.0, now);
    for _ in 0..20 {
        let middle = (low + high) / 2.0;
        if gold_at(lane, middle) < gold {
            low = middle;
        } else {
            high = middle;
        }
    }
    high
}

/// The inventory with a minute for every item: the real one where it is known, else the minute
/// the gold for it and for all before it was there, at the pace this player really had.
pub(crate) fn dated(
    catalog: &Catalog,
    lane: Lane,
    now: f64,
    earned: f64,
    items: &[Item],
) -> Vec<Owned> {
    let pace = (earned / gold_at(lane, now).max(1.0)).max(0.1);
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&at| {
        catalog
            .get(items[at].id)
            .map_or(u8::MAX, |item| rank(item.kind))
    });
    let mut since = vec![now; items.len()];
    let mut total = 0.0;
    for at in order {
        total += catalog.price(items[at].id);
        since[at] = items[at]
            .since
            .unwrap_or_else(|| minute_of(lane, total / pace, now))
            .clamp(0.0, now);
    }
    let dated = items.iter().zip(since);
    dated
        .map(|(item, since)| Owned { id: item.id, since })
        .collect()
}
