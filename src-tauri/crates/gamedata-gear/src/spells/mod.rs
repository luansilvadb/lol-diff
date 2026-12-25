//! A sheet for every summoner spell the app lists.

mod recipes;

use std::cell::RefCell;
use std::collections::BTreeSet;

use gamedata::gear::SpellSheet;
use gamedata::kit::Charges;
use serde_json::Value as Json;

use crate::detect::{self, Finding};
use crate::make::{run, Out, Subject};
use crate::record::Record;
use crate::sources::Sources;

/// A cast range this long is the whole map.
const GLOBAL: f64 = 20_000.0;

struct Listed {
    id: u32,
    key: String,
    name: String,
}

fn listed(app: &Json) -> Vec<Listed> {
    let text = |spell: &Json, field: &str| spell.get(field).and_then(Json::as_str).unwrap_or_default().to_string();
    let spells = app.as_array().into_iter().flatten();
    spells
        .filter_map(|spell| {
            let id = u32::try_from(spell.get("id")?.as_u64()?).ok()?;
            Some(Listed { id, key: text(spell, "key"), name: text(spell, "nameEn") })
        })
        .collect()
}

fn first(node: &Json, key: &str) -> Option<f64> {
    node.pointer(&format!("/mSpell/{key}/0")).and_then(Json::as_f64)
}

fn charges(node: &Json) -> Option<Charges> {
    let max = first(node, "mMaxAmmo").filter(|max| *max > 1.0)?;
    let recharge = first(node, "mAmmoRechargeTime")?;
    Some(Charges { max: max.round() as u8, recharge: vec![recharge] })
}

fn record(sources: &Sources, key: &str) -> Option<(Record, Json)> {
    let node = sources.shared.get(format!("Shared/Spells/{key}"))?;
    let mut record = Record::spell(node);
    // Teleport's later form keeps its figures on a record of its own.
    if key == recipes::TELEPORT {
        if let Some(later) = sources.shared.get(recipes::UPGRADED_TELEPORT) {
            record.borrow_missing(Record::spell(later));
        }
    }
    Some((record, node.clone()))
}

fn sheet(sources: &Sources, spell: &Listed, findings: &mut Vec<Finding>) -> Option<SpellSheet> {
    let (record, node) = record(sources, &spell.key)?;
    let used = RefCell::new(BTreeSet::new());
    let mut out = Out::default();
    match recipes::recipe(&spell.key) {
        Some(recipe) => run(Subject { record: &record, name: &spell.name, text: "" }, &used, &mut out, &recipe),
        None => out.unresolved(&spell.name, "a new summoner spell nobody wrote down"),
    }
    let cooldown = first(&node, "cooldownTime").unwrap_or(0.0);
    if cooldown <= 0.0 {
        out.unresolved(&spell.name, "the record holds no cooldown");
    }
    findings.extend(detect::loose(&spell.name, "", &record, &used.into_inner(), &out.pieces));
    Some(SpellSheet {
        id: spell.id,
        key: spell.key.clone(),
        name: spell.name.clone(),
        cooldown,
        charges: charges(&node),
        range: first(&node, "castRange").filter(|range| *range > 0.0 && *range < GLOBAL),
        pieces: out.pieces,
        utility: out.utility,
        unresolved: out.unresolved,
        review: out.review,
    })
}

pub fn read(sources: &Sources, findings: &mut Vec<Finding>) -> Vec<SpellSheet> {
    let mut sheets = Vec::new();
    for spell in listed(&sources.app_spells) {
        match sheet(sources, &spell, findings) {
            Some(sheet) => sheets.push(sheet),
            None => findings.push(Finding::new(&spell.name, "the game files hold no record for this spell")),
        }
    }
    sheets.sort_by_key(|sheet| sheet.id);
    sheets
}
