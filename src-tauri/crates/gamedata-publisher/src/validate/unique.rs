//! No id twice.

use std::collections::HashSet;
use std::fmt::Display;
use std::hash::Hash;

use gamedata::cdn::codes;

use super::{Database, Reasons};

fn repeated<T: Eq + Hash + Display + Clone>(what: &str, ids: impl Iterator<Item = T>, reasons: &mut Reasons) {
    let mut seen = HashSet::new();
    for id in ids {
        if !seen.insert(id.clone()) {
            let case = format!("{what} {id}");
            reasons.add(codes::DUPLICATE_ID, &case, &case);
        }
    }
}

pub(super) fn check(db: &Database, reasons: &mut Reasons) {
    repeated("champion", db.champions.iter().map(|c| c.id.as_str()), reasons);
    repeated("champion key", db.champions.iter().map(|c| c.key), reasons);
    repeated("item", db.items.iter().map(|i| i.id), reasons);
    let trees = &db.runes.trees;
    let runes = trees.iter().flat_map(|tree| tree.slots.iter().flatten().map(|rune| rune.id));
    repeated("rune", trees.iter().map(|tree| tree.id).chain(runes), reasons);
    repeated("stat shard", db.runes.shards.iter().map(|shard| shard.id), reasons);
    repeated("summoner spell", db.summoners.iter().map(|spell| spell.id), reasons);
}
