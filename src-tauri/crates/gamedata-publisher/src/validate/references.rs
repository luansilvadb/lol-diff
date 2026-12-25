//! `from` and `into` name items that exist. Many name one the shop does not sell (Arena
//! versions, quest upgrades, retired boots), which the client's items.json still lists; an id it
//! does not list at all is broken.

use std::collections::HashSet;

use gamedata::cdn::codes;

use super::{Database, Reasons};

pub(super) fn check(db: &Database, declared: Option<&[u32]>, reasons: &mut Reasons) {
    let Some(declared) = declared else { return };
    let known: HashSet<u32> = db.items.iter().map(|item| item.id).chain(declared.iter().copied()).collect();
    for item in &db.items {
        for (field, ids) in [("from", &item.from), ("into", &item.into)] {
            for id in ids.iter().filter(|id| !known.contains(id)) {
                let case = format!("{} ({}): {field} names {id}", item.name_en, item.id);
                reasons.add(codes::BROKEN_REFERENCE, format!("item {} {field} {id}", item.id), case);
            }
        }
    }
}
