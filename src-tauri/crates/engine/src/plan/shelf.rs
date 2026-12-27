//! Items as the game lists them, as the planner knows them and as a build shows them.

use super::book::Book;
use super::question::ItemSeat;
use crate::{is_finished_boots, Db, Field, HiddenBoots, ItemIds};

const BASIC_BOOTS: u32 = 1001;
// The pair a rune gives: plain boots to every recipe.
const RUNE_BOOTS: u32 = 2422;

/// Whether the game sells the player no boots yet: a rune brings the first pair, later on.
pub(super) fn waits_for_boots(db: &Db, book: &Book, me: &ItemSeat, minute: f64) -> bool {
    let shod = me.items.iter().flatten().any(|item| is_any_boots(db, item.id));
    let runes = me.runes.as_deref().unwrap_or_default();
    !shod && coach::waits_for_boots(&book.sheets, runes, me.takedowns.unwrap_or(0), minute)
}

fn category(db: &Db, id: u32) -> &str {
    db.item(id).map_or("", |item| item.category.as_str())
}

pub(super) fn is_boots(db: &Db, id: u32) -> bool {
    is_finished_boots(db, f64::from(id))
}

/// Plain ones as well.
pub(crate) fn is_any_boots(db: &Db, id: u32) -> bool {
    id == BASIC_BOOTS || is_boots(db, id)
}

/// Something a build is made of, bought in full.
pub(super) fn is_finished(db: &Db, id: u32) -> bool {
    matches!(category(db, id), "legendary" | "epic") || is_boots(db, id)
}

/// Bought once, at the start of a match. Long Sword and Dark Seal are parts as well: any time will do.
pub(super) fn is_start(db: &Db, id: u32) -> bool {
    match category(db, id) {
        "jungle" | "support" => true,
        "starter" => db.item(id).is_some_and(|item| item.into.is_empty()),
        _ => false,
    }
}

fn whole(id: Option<f64>) -> Option<u32> {
    id.filter(|id| id.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(id)).map(|id| id as u32)
}

/// Whether `id`, as `held` tells it, is the pair a rune gave: it comes wherever its owner is.
pub(super) fn is_free_pair(id: u32, items: &ItemIds, hidden: Option<&HiddenBoots>) -> bool {
    let unlisted = hidden.and_then(|hidden| hidden.id.value().copied());
    let mut all = items.iter().copied().flatten().chain(unlisted);
    id == BASIC_BOOTS && all.any(|held| held == f64::from(RUNE_BOOTS))
}

/// Boots in the slot the game does not list. `usual`: the pair taken for finished ones nobody saw.
fn hidden_boots(hidden: Option<&HiddenBoots>, usual: Option<u32>) -> Option<u32> {
    let hidden = hidden?;
    let seen = whole(hidden.id.value().copied());
    let finished = hidden.finished == Field::Value(true);
    seen.or_else(|| finished.then_some(usual).flatten())
}

/// What an inventory holds that matters to a plan: potions and wards come and go, and an id nobody
/// describes says nothing.
pub(super) fn held(db: &Db, book: &Book, items: &ItemIds, hidden: Option<&HiddenBoots>, usual: Option<u32>) -> Vec<u32> {
    let known = |&id: &u32| db.item(id).is_some() || book.describes(id);
    // Pairs that are not sold are not described either, but they end the boots all the same.
    let finished = db.items().iter().find(|item| item.category == "boots").map(|item| item.id);
    let read = |id: u32| match id {
        RUNE_BOOTS => Some(BASIC_BOOTS),
        id if known(&id) => Some(id),
        id if is_boots(db, id) => usual.or(finished),
        _ => None,
    };
    let listed = items.iter().filter_map(|&id| whole(id));
    let all = listed.chain(hidden_boots(hidden, usual)).filter_map(read);
    all.filter(|&id| !matches!(category(db, id), "consumable" | "trinket")).collect()
}
