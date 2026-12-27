//! Which finished items the engine may recommend next: those the search of `advisor` chooses from for
//! the item of this place.

use advisor::{Catalog, Kind};

use super::record::Decision;
use crate::advise::Question;

/// Whether whoever stood there could still make `id`: they do not have it, nor anything it cannot be
/// held with.
pub fn open_to(catalog: &Catalog, one: &Decision, id: u32) -> bool {
    let items = one.mine().items.iter().copied();
    let complete: Vec<u32> = items.filter(|&id| catalog.is_complete(id)).collect();
    let has = complete
        .iter()
        .any(|&other| catalog.bought_as(other) == Some(id));
    !has && catalog.legal(&[complete.as_slice(), &[id]].concat())
}

/// What I hold that is finished, and the finished items of it by the name they were bought under.
struct Held {
    complete: Vec<u32>,
    bought: Vec<u32>,
    /// Those, the boots, and what else was chosen that a build has to go with.
    with: Vec<u32>,
}

fn held(asked: &Question) -> Held {
    let catalog = &asked.judge.book.catalog;
    let owned = asked.request.player.owned.iter().map(|one| one.id);
    let complete: Vec<u32> = owned.filter(|&id| catalog.is_complete(id)).collect();
    let each = complete.iter();
    let bought: Vec<u32> = each.filter_map(|&id| catalog.bought_as(id)).collect();
    let worn = complete.iter().filter_map(|&id| catalog.worn_as(id));
    let with = bought.iter().copied().chain(worn);
    Held {
        with: with.chain(asked.request.going.iter().copied()).collect(),
        complete,
        bought,
    }
}

/// The items there are for the next place, none of them asked about yet.
pub(super) fn choices(asked: &Question) -> Vec<u32> {
    let (request, held) = (&asked.request, held(asked));
    let (catalog, player) = (&asked.judge.book.catalog, &request.player);
    let mine = |id: u32| player.owned.iter().any(|one| one.id == id);
    let there = |id: &u32| {
        let Some(item) = catalog.get(*id).filter(|item| item.kind == Kind::Finished) else {
            return false;
        };
        let legal = catalog.legal(&[held.complete.as_slice(), &[*id]].concat());
        legal && !mine(*id) && (player.ranged || !item.ranged_only)
    };
    let all = request.candidates.iter().flatten().copied();
    let all: Vec<u32> = all.filter(there).collect();
    let going = |with: &[u32]| -> Vec<u32> {
        let goes = |id: &u32| request.apart.goes(*id, with) || request.places.begun.contains(id);
        all.iter().copied().filter(goes).collect()
    };
    let place = held.bought.len();
    // What goes with nothing that was chosen is let go of from the least certain on.
    let mut out = going(&held.with);
    if out.is_empty() {
        out = going(&held.bought);
    }
    if out.is_empty() {
        out.clone_from(&all);
    }
    let open = out.clone();
    let may = |id: &u32| {
        let takes = request
            .places
            .takes(place, *id, |other| open.contains(&other));
        takes || request.places.begun.contains(id)
    };
    out.retain(may);
    out
}
