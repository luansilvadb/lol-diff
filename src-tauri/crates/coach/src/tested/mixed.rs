//! What does not go together of what was tried in a lane, from how often it met there.

use advisor::Apart;

use super::choices::{first_ability, keystone, Choices, ABILITIES};
use super::pairs::{Met, Thing};
use super::table::{Enough, Tried};

/// The large items of a whole build: a choice that leaves fewer than these has items of its own.
pub(super) const WHOLE: usize = 6;

/// The name a thing goes by in an `Apart`.
fn id(thing: Thing) -> u32 {
    match thing {
        Thing::Item(id) => id,
        Thing::Keystone(id) => keystone(id),
        Thing::First(key) => first_ability(key.saturating_sub(1) as usize),
    }
}

/// The keystones and the first abilities that were tried. Any rune is in the list of `tried`, and
/// only as a keystone was one counted.
fn made(met: &Met, tried: &Tried, enough: &Enough) -> Vec<Thing> {
    let keystones = tried.runes.iter().map(|&id| Thing::Keystone(id));
    let all = keystones.chain((1..=ABILITIES).map(Thing::First));
    all.filter(|&choice| enough.often(met.times(choice), met.matches()))
        .collect()
}

/// Of `finished`, those that whoever makes `choice` did try and the lane did not.
fn own(met: &Met, tried: &[u32], finished: &[u32], choice: Thing, enough: &Enough) -> Vec<u32> {
    let goes = |id: u32| !met.apart(choice, Thing::Item(id), enough);
    if tried.iter().filter(|&&id| goes(id)).count() >= WHOLE {
        return Vec::new();
    }
    let others = finished.iter().copied().filter(|id| !tried.contains(id));
    others
        .filter(|&id| met.tried_with(choice, Thing::Item(id), enough) && goes(id))
        .collect()
}

/// Every one of `these` with every one of `those` that it does not go with, the lower id first.
fn refused<'t>(
    met: &'t Met,
    these: &'t [Thing],
    those: &'t [Thing],
    enough: &'t Enough,
) -> impl Iterator<Item = (u32, u32)> + 't {
    let pairs = these
        .iter()
        .flat_map(move |&one| those.iter().map(move |&other| (one, other)));
    let pairs = pairs.filter(move |&(one, other)| one != other && met.apart(one, other, enough));
    pairs.map(|(one, other)| (id(one).min(id(other)), id(one).max(id(other))))
}

/// What there is to choose from, by id.
#[derive(Clone, Copy)]
pub(super) struct Shelf<'s> {
    pub finished: &'s [u32],
    /// Those of `finished` that are new to everyone: they may be recommended before a champion is
    /// said to have tried them, and so have to go with the rest all the same.
    pub new: &'s [u32],
    /// None where the count does not see them.
    pub boots: &'s [u32],
}

/// Fills in the pairs of `tried`, and tells those of the choices that are no item.
pub(super) fn mixed(met: &Met, tried: &mut Tried, shelf: Shelf, enough: &Enough) -> Choices {
    let made = made(met, tried, enough);
    let own = made.iter().map(|&choice| {
        let own = own(met, &tried.items, shelf.finished, choice, enough);
        (id(choice), own)
    });
    let own = own.filter(|(_, items)| !items.is_empty()).collect();
    let mut out = Choices {
        own,
        ..Choices::default()
    };
    let own = out.own.values().flatten();
    let items = tried.items.iter().chain(own).chain(shelf.new);
    let items = items.map(|&id| Thing::Item(id));
    let mut items: Vec<Thing> = items.collect();
    items.sort_unstable();
    items.dedup();
    let worn = shelf.boots.iter().filter(|id| !tried.unworn.contains(id));
    let worn: Vec<Thing> = worn.map(|&id| Thing::Item(id)).collect();
    let pairs = refused(met, &items, &items, enough).chain(refused(met, &items, &worn, enough));
    tried.apart = Apart(pairs.collect());
    // Nobody chooses two keystones, or finishes two abilities first.
    let (keystones, firsts): (Vec<Thing>, Vec<Thing>) = made
        .iter()
        .partition(|choice| matches!(choice, Thing::Keystone(_)));
    let bought = [items, worn].concat();
    let pairs = refused(met, &bought, &made, enough);
    out.apart = Apart(
        pairs
            .chain(refused(met, &keystones, &firsts, enough))
            .collect(),
    );
    out
}
