//! What the next run compares with, which travels in the sheets themselves: a short name of what
//! each was read from, what it already lacked and whether it is under study.

use std::collections::BTreeSet;

use gamedata::{kit_key, DbTexts};
use gamedata_builder::review::Evidence;
use serde_json::json;

use super::compare::gap;
use super::review::{Kits, Studied};
use super::write::{self, GearFile};
use super::{prove, Base, Kind};
use crate::files::sha256;

/// A short name of everything the game and its texts say of one record.
pub(super) fn record(evidence: &Evidence, english: &DbTexts, kind: Kind, id: &str) -> String {
    let number: u32 = id.parse().unwrap_or_default();
    let mut said = Vec::new();
    match kind {
        Kind::Champion => {
            said.extend_from_slice(evidence.champions.get(id).copied().unwrap_or_default());
            let words = evidence.words.get(&kit_key(id)).into_iter().flatten();
            words.for_each(|one| said.extend_from_slice(one.words.as_bytes()));
            said.extend(serde_json::to_vec(&english.champions.get(id)).unwrap_or_default());
        }
        Kind::Item => {
            said.extend_from_slice(evidence.items.get(&number).map_or("", String::as_str).as_bytes());
            said.extend_from_slice(evidence.shared);
            said.extend(serde_json::to_vec(&english.items.get(&number)).unwrap_or_default());
        }
        Kind::Rune => {
            said.extend_from_slice(evidence.runes.get(&number).map_or("", String::as_str).as_bytes());
            said.extend_from_slice(evidence.shared);
            said.extend(serde_json::to_vec(&english.runes.get(&number)).unwrap_or_default());
        }
    }
    sha256(&said).chars().take(16).collect()
}

/// The full tooltips of a champion, which the database itself does not carry.
pub(super) fn tooltips(evidence: &Evidence, id: &str) -> String {
    let said: String = evidence.words.get(&kit_key(id)).into_iter().flatten().map(|one| one.words.as_str()).collect();
    sha256(said.as_bytes()).chars().take(16).collect()
}

pub(super) fn remembered(base: &Base, kind: Kind, id: &str, field: &str) -> Option<String> {
    let sheet = match kind {
        Kind::Champion => base.kit(id),
        _ => base.sheet(kind, id.parse().ok()?),
    };
    sheet?.get("proof")?.get(field)?.as_str().map(str::to_string)
}

// What the next run compares with travels in the sheets themselves.
pub(super) fn remember(sheets: (&mut Kits, &mut GearFile), candidate: &Base, evidence: &Evidence, studied: &Studied) {
    let (kits, gear) = sheets;
    let proof = |kind: Kind, id: &str| {
        let gaps: Vec<String> = prove(candidate, kind, id).iter().filter(|f| f.sure).map(gap).collect();
        let record = record(evidence, candidate.parts().english, kind, id);
        let mut proof = json!({ "record": record, "gaps": gaps, "formed": true });
        if kind == Kind::Champion {
            proof["said"] = json!(tooltips(evidence, id));
        }
        if let Some(places) = studied.get(&kind).and_then(|all| all.get(id)) {
            proof["study"] = json!(places);
        }
        proof
    };
    for (id, _) in candidate.ids(Kind::Champion) {
        if let Some(sheet) = kits.remove(&kit_key(&id)) {
            kits.insert(kit_key(&id), write::proved(sheet, &proof(Kind::Champion, &id)));
        }
    }
    for (kind, sheets) in [(Kind::Item, &mut gear.items), (Kind::Rune, &mut gear.runes)] {
        let known: BTreeSet<String> = candidate.ids(kind).into_iter().map(|(id, _)| id).collect();
        for sheet in sheets {
            let id = write::id(sheet).map(|id| id.to_string()).unwrap_or_default();
            if known.contains(&id) {
                *sheet = write::proved(sheet.clone(), &proof(kind, &id));
            }
        }
    }
}
