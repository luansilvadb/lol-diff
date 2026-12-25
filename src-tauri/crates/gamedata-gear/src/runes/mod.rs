//! A sheet for every rune the app lists: keystones and minor runes.

mod domination;
mod index;
mod inspiration;
mod precision;
mod precision_minor;
mod resolve;
mod resolve_minor;
mod sorcery;
mod sorcery_minor;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use gamedata::gear::RuneSheet;
use serde_json::Value as Json;

use crate::auto;
use crate::detect::{self, Finding};
use crate::make::{run, Out, Subject};
use crate::record::Record;
use crate::sources::Sources;

struct Listed {
    id: u32,
    name: String,
    tree: u32,
    row: u8,
}

fn array<'a>(node: &'a Json, key: &str) -> &'a [Json] {
    node.get(key).and_then(Json::as_array).map_or(&[], Vec::as_slice)
}

fn listed(app: &Json) -> Vec<Listed> {
    let number = |node: &Json| node.get("id").and_then(Json::as_u64).and_then(|v| u32::try_from(v).ok());
    let mut listed = Vec::new();
    for tree in array(app, "trees") {
        for (row, slot) in (0u8..).zip(array(tree, "slots")) {
            for rune in slot.as_array().into_iter().flatten() {
                let (Some(id), Some(tree)) = (number(rune), number(tree)) else { continue };
                let name = rune.get("nameEn").and_then(Json::as_str).unwrap_or_default().to_string();
                listed.push(Listed { id, name, tree, row });
            }
        }
    }
    listed
}

/// Every rune and shard record, by its number.
pub fn records(perks: &Json) -> BTreeMap<u32, &Json> {
    let all = perks.as_object().into_iter().flatten();
    all.filter_map(|(_, node)| {
        let id = node.get("mPerkId").and_then(Json::as_u64)?;
        Some((u32::try_from(id).ok()?, node))
    })
    .collect()
}

pub fn tooltip(sources: &Sources, node: &Json) -> String {
    let key = node.get("mTooltipNameLocalizationKey").and_then(Json::as_str);
    let text = key.and_then(|key| sources.strings.get(key)).unwrap_or_default();
    sources.strings.expand(text).text
}

fn sheet(sources: &Sources, rune: &Listed, node: &Json, findings: &mut Vec<Finding>) -> RuneSheet {
    let script = node.get("mPerkName").and_then(Json::as_str).unwrap_or_default();
    let mut record = Record::perk(node);
    // Runes that hand out an item keep its numbers on the item.
    for id in index::borrows(script) {
        if let Some(item) = sources.items.get(format!("Items/{id}")) {
            record.borrow(Record::item(item));
        }
    }
    let text = tooltip(sources, node);
    let subject = Subject { record: &record, name: &rune.name, text: &text };
    let used = RefCell::new(BTreeSet::new());
    let mut out = Out::default();
    match index::recipe(script) {
        Some(recipe) => run(subject, &used, &mut out, &recipe),
        None => auto::read(subject, false, &used, &mut out),
    }
    if text.is_empty() {
        out.unresolved(&rune.name, "the strings hold no tooltip for it");
    }
    findings.extend(detect::loose(&rune.name, &text, &record, &used.into_inner(), &out.pieces));
    if out.pieces.is_empty() && out.growth.is_empty() && out.utility.is_empty() && out.unresolved.is_empty() {
        findings.push(Finding::new(&rune.name, "the rune left no piece"));
    }
    RuneSheet {
        id: rune.id,
        name: rune.name.clone(),
        tree: rune.tree,
        row: rune.row,
        pieces: out.pieces,
        growth: out.growth,
        utility: out.utility,
        unresolved: out.unresolved,
        review: out.review,
    }
}

pub fn read(sources: &Sources, findings: &mut Vec<Finding>) -> Vec<RuneSheet> {
    let records = records(&sources.perks);
    let mut sheets = Vec::new();
    for rune in listed(&sources.app_runes) {
        match records.get(&rune.id) {
            Some(node) => sheets.push(sheet(sources, &rune, node, findings)),
            None => findings.push(Finding::new(&rune.name, "the game files hold no record for this rune")),
        }
    }
    sheets.sort_by_key(|sheet| sheet.id);
    sheets
}
