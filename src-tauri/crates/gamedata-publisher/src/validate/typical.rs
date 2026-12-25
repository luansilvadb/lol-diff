//! The table of usual builds (typical.json): somebody for every lane, something to buy for whoever
//! is played there, and nothing in it that the database does not have.

use std::collections::HashSet;

use coach::{Build, Typical};
use gamedata::cdn::codes;
use gamedata::{kit_key, Champion, ROLES, TYPICAL_FILE};
use serde::Deserialize;

use super::{Database, Reasons};
use crate::limits::played;

struct Known {
    items: HashSet<u32>,
    runes: HashSet<u32>,
    shards: HashSet<u32>,
    spells: HashSet<u32>,
}

impl Known {
    fn of(db: &Database) -> Self {
        let trees = db.runes.trees.iter().flat_map(|tree| tree.slots.iter().flatten());
        Self {
            items: db.items.iter().map(|item| item.id).collect(),
            runes: trees.map(|rune| rune.id).collect(),
            shards: db.runes.shards.iter().map(|shard| shard.id).collect(),
            spells: db.summoners.iter().map(|spell| spell.id).collect(),
        }
    }

    // What a build names that the database lacks, and how the reason calls it.
    fn lacks<'a>(&'a self, build: &'a Build) -> impl Iterator<Item = (&'static str, u32)> + 'a {
        let ties = build.ties.iter().flat_map(|tied| &tied.order);
        let items = build.start.iter().chain(&build.order).chain(ties).map(|id| ("item", id, &self.items));
        let runes = build.runes.iter().map(|id| ("rune", id, &self.runes));
        let shards = build.shards.iter().map(|id| ("shard", id, &self.shards));
        let spells = build.spells.iter().map(|id| ("spell", id, &self.spells));
        let named = items.chain(runes).chain(shards).chain(spells);
        named.filter(|(_, id, known)| !known.contains(id)).map(|(what, id, _)| (what, *id))
    }
}

fn builds(db: &Database, table: &Typical, reasons: &mut Reasons) {
    let known = Known::of(db);
    let sheet = |champion: &&Champion| db.kits.get(kit_key(&champion.id)).is_some();
    let mut broken = |subject: &str, case: String| reasons.add(codes::BROKEN_TABLE, subject, case);
    // Without a sheet nobody can plan for a champion; how many may lack one is `sheets`' to say.
    for champion in db.champions.iter().filter(sheet) {
        let id = champion.id.as_str();
        let lanes = table.builds.get(id);
        if lanes.is_none_or(|lanes| lanes.is_empty()) {
            broken(id, format!("{id}: no usual build"));
            continue;
        }
        for lane in ROLES.iter().filter(|lane| played(champion, lane)) {
            if lanes.is_none_or(|lanes| !lanes.contains_key(*lane)) {
                broken(&format!("{id} {lane}"), format!("{id} {lane}: no usual build"));
            }
        }
    }
    for (id, lanes) in &table.builds {
        for (lane, build) in lanes {
            if build.order.is_empty() || build.start.is_empty() {
                broken(&format!("{id} {lane} empty"), format!("{id} {lane}: nothing to buy"));
            }
            for (what, named) in known.lacks(build) {
                let case = format!("{id} {lane}: {what} {named} is not in the database");
                broken(&format!("{id} {lane} {what} {named}"), case);
            }
        }
    }
}

pub(super) fn check(db: &Database, reasons: &mut Reasons) {
    let table = match Typical::deserialize(&db.typical) {
        Ok(table) => table,
        Err(e) => return reasons.add(codes::UNREADABLE, TYPICAL_FILE, format!("{TYPICAL_FILE}: {e}")),
    };
    for lane in ROLES {
        if table.cast.get(lane).is_none_or(Vec::is_empty) {
            reasons.add(codes::BROKEN_TABLE, lane, format!("nobody stands for {lane}"));
        }
    }
    builds(db, &table, reasons);
}
