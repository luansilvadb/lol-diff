//! What a part in the bag says of the next purchase. One part goes into many items, and whoever has
//! it is after what everybody makes of it: it lets in something that nobody has there only where
//! nothing that was tried there is made of it.

use advisor::{Catalog, Kind};

use super::table::Tried;
use crate::known::Match;

/// Finished items and boots that a part I am seen to hold lets me go for, though they were not tried
/// as the next one or with what I have finished.
pub(super) fn begun(catalog: &Catalog, tried: &Tried, known: &Match) -> Vec<u32> {
    let kind = |id: u32| catalog.get(id).map(|item| item.kind);
    let items = known.me.items.iter().flatten().map(|item| item.id);
    // The basic boots go into every pair and tell nothing of which one I am after.
    let bag: Vec<u32> = items
        .filter(|&id| kind(id) != Some(Kind::BasicBoots))
        .collect();
    let mut out: Vec<u32> = bag
        .iter()
        .flat_map(|&part| told_by(catalog, tried, &bag, part))
        .collect();
    // A pair that was being recommended and is begun stays, whatever else its part goes into. An
    // item does as well, and `advisor` sees to that.
    let before = known.previous.iter().flat_map(|previous| &previous.order);
    let pair = |id: &u32| matches!(kind(*id), Some(Kind::Boots | Kind::BootsUpgrade));
    let mine = |id: &u32| bag.iter().any(|&part| catalog.uses(*id, part));
    out.extend(before.copied().filter(|id| pair(id) && mine(id)));
    out
}

/// The same for one `part` of `bag`.
fn told_by(catalog: &Catalog, tried: &Tried, bag: &[u32], part: u32) -> Vec<u32> {
    let held: Vec<u32> = bag.iter().filter_map(|&id| catalog.bought_as(id)).collect();
    let next = match held.len() {
        0 => &tried.first,
        1 => &tried.second,
        _ => &tried.items,
    };
    let complete = bag.iter().copied().filter(|&id| catalog.is_complete(id));
    let complete: Vec<u32> = complete.collect();
    let fits = |id: u32| catalog.legal(&[complete.as_slice(), &[id]].concat());
    let made = catalog.iter().filter(|item| catalog.uses(item.id, part));
    let (usual, others): (Vec<_>, Vec<_>) = made.partition(|item| {
        let worn = item.kind == Kind::Boots && !tried.unworn.contains(&item.id);
        (worn || next.contains(&item.id)) && fits(item.id)
    });
    if usual.is_empty() {
        return others.iter().map(|item| item.id).collect();
    }
    // Tried there, and by nobody with what is held: only that is not asked of them.
    let usual: Vec<u32> = usual.iter().map(|item| item.id).collect();
    if usual.iter().any(|&id| tried.apart.goes(id, &held)) {
        return Vec::new();
    }
    usual
}
