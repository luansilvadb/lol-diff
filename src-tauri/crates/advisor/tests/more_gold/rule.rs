//! The rule as the player sees it, and fights that never make up their mind.

use advisor::{Catalog, Held, Judge, Kind};

use crate::common::By;

/// A number below `n` that says nothing, the same for the same question.
pub fn whim(seed: u64, n: u64) -> u64 {
    let mixed = (seed + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mixed = (mixed ^ (mixed >> 31)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (mixed ^ (mixed >> 29)) % n
}

/// Fights that like other parts each time they are asked, and any finished item more than those.
pub fn fickle(catalog: &Catalog, seed: u64) -> impl Judge + '_ {
    By(move |held: &Held, _, _| {
        let worth = |id: u32| {
            let liked = whim(seed * 10_000 + u64::from(id), 1000) as f64 / 1000.0;
            let part = matches!(
                catalog.get(id).map(|item| item.kind),
                Some(Kind::Component | Kind::BasicBoots | Kind::Starter)
            );
            let most = if part { 0.2 + 1.6 * liked } else { 3.0 + liked };
            most * catalog.price(id) / 1000.0
        };
        held.items().iter().map(|item| worth(item.id)).sum()
    })
}

/// Takes `id` out of `list`, or else whatever of its recipe is there.
fn take(catalog: &Catalog, list: &mut Vec<u32>, id: u32) {
    if let Some(at) = list.iter().position(|&other| other == id) {
        list.remove(at);
        return;
    }
    let from = catalog.get(id).map(|item| item.from.clone());
    for part in from.unwrap_or_default() {
        take(catalog, list, part);
    }
}

/// What was on the list and is neither on the new one nor in anything of it.
pub fn dropped(catalog: &Catalog, before: &[u32], now: &[u32]) -> Vec<u32> {
    let mut left = before.to_vec();
    for &id in now {
        take(catalog, &mut left, id);
    }
    left
}

/// Whether anything was traded: the list lost something, or shows another thing first.
pub fn is_traded(catalog: &Catalog, before: &[u32], now: &[u32]) -> bool {
    let first = |list: &[u32]| list.iter().copied().take(1).collect::<Vec<u32>>();
    !dropped(catalog, before, now).is_empty()
        || !dropped(catalog, &first(before), &first(now)).is_empty()
}
