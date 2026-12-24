//! Every icon a record names is there and is not empty.

use std::path::Path;

use gamedata::cdn::{check_path, codes};

use super::{Database, Reasons};

fn icons(db: &Database) -> impl Iterator<Item = &str> {
    let champions = db.champions.iter().flat_map(|c| {
        [c.icon.as_str(), c.passive_icon.as_str()].into_iter().chain(c.spells.iter().map(|spell| spell.icon.as_str()))
    });
    let trees = db.runes.trees.iter().flat_map(|tree| {
        let runes = tree.slots.iter().flatten().map(|rune| rune.icon.as_str());
        std::iter::once(tree.icon.as_str()).chain(runes)
    });
    champions
        .chain(db.items.iter().map(|item| item.icon.as_str()))
        .chain(trees)
        .chain(db.runes.shards.iter().map(|shard| shard.icon.as_str()))
        .chain(db.summoners.iter().map(|spell| spell.icon.as_str()))
}

pub(super) fn check(db: &Database, folder: &Path, reasons: &mut Reasons) {
    for icon in icons(db) {
        let there = check_path(icon).is_ok()
            && std::fs::metadata(folder.join(icon)).is_ok_and(|file| file.is_file() && file.len() > 0);
        if !there {
            reasons.add(codes::MISSING_ICON, icon, icon);
        }
    }
}
