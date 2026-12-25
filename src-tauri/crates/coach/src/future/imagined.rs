//! The inventory of someone nobody has looked at yet.

use advisor::{Catalog, Kind, Opening, Owned, Player, Timeline};

use crate::known::spent;
use crate::typical::Build;

/// What a player of this lane usually holds at `minute`, having gone by `build` from the start.
pub(crate) fn imagined(
    catalog: &Catalog,
    start: &Player,
    build: &Build,
    minute: f64,
) -> Vec<Owned> {
    let opening: Vec<Owned> = build
        .start
        .iter()
        .map(|&id| Owned { id, since: 0.0 })
        .collect();
    let earned = 500.0;
    let player = Player {
        minute: 0.0,
        earned,
        gold: (earned - spent(catalog, build.start.iter().copied())).max(0.0),
        owned: opening,
        ..start.clone()
    };
    let first = Opening::At(advisor::visit_gap(0.0));
    let timeline = Timeline::run(catalog, &player, &build.order, first, minute);
    let held = timeline.held_at(catalog, minute);
    let mut bought: Vec<Owned> = build
        .start
        .iter()
        .map(|&id| Owned { id, since: 0.0 })
        .collect();
    let done = timeline.completions().iter();
    bought.extend(done.map(|&(id, since)| Owned { id, since }));
    let has = |id: u32| held.items().iter().any(|item| item.id == id);
    // What turned into something else is given back as it was bought, or it would start over.
    let mut turned = bought
        .iter()
        .filter(|o| !has(o.id) && !timeline.sold().contains(&o.id));
    let mut original = |id: u32| {
        let whole = bought.iter().find(|o| o.id == id).copied();
        let transformed = catalog.get(id).is_some_and(|i| i.kind == Kind::Transformed);
        whole.or_else(|| {
            if transformed {
                turned.next().copied()
            } else {
                None
            }
        })
    };
    let items = held.items().iter();
    items
        .map(|item| {
            original(item.id).unwrap_or(Owned {
                id: item.id,
                since: minute,
            })
        })
        .collect()
}
