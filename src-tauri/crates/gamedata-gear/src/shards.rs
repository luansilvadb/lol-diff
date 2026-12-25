//! The stat shards of the rune page.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use gamedata::gear::{GearStat, On, ShardSheet, Trigger};
use serde_json::Value as Json;

use crate::calc::{by_level, scale};
use crate::detect::{self, Finding};
use crate::make::*;
use crate::record::Record;
use crate::runes;
use crate::sources::Sources;

fn hold(r: &Reader, out: &mut Out, stats: &[(GearStat, gamedata::kit::Formula)]) {
    let effects = stats.iter().map(|(stat, amount)| grant(*stat, amount.clone(), None)).collect();
    out.piece(r.name, Trigger::Always, On::Owner, effects);
}

// Some shards write a percent, which the sheets keep as a share.
fn percent(r: &Reader, name: &str) -> Read<gamedata::kit::Formula> {
    Ok(scale(r.num(name)?, 0.01))
}

fn adaptive(r: &Reader, out: &mut Out) -> Read<()> {
    hold(r, out, &[(GearStat::AdaptiveForce, r.num("StatGain2")?)]);
    // The same force written as attack damage.
    r.opt("StatGain1");
    Ok(())
}

fn attack_speed(r: &Reader, out: &mut Out) -> Read<()> {
    hold(r, out, &[(GearStat::AttackSpeed, percent(r, "StatGain")?)]);
    Ok(())
}

fn haste(r: &Reader, out: &mut Out) -> Read<()> {
    hold(r, out, &[(GearStat::AbilityHaste, r.num("HasteGain")?)]);
    Ok(())
}

fn move_speed(r: &Reader, out: &mut Out) -> Read<()> {
    hold(r, out, &[(GearStat::MoveSpeedPercent, percent(r, "StatGain1")?)]);
    Ok(())
}

fn health_by_level(r: &Reader, out: &mut Out) -> Read<()> {
    let health = by_level(r.v("StatGainMin")?, r.v("StatGainMax")?);
    hold(r, out, &[(GearStat::Health, health)]);
    Ok(())
}

fn health(r: &Reader, out: &mut Out) -> Read<()> {
    hold(r, out, &[(GearStat::Health, r.num("StatGain")?)]);
    Ok(())
}

fn tenacity(r: &Reader, out: &mut Out) -> Read<()> {
    let share = percent(r, "StatGain")?;
    hold(r, out, &[(GearStat::Tenacity, share.clone()), (GearStat::SlowResist, share)]);
    Ok(())
}

fn recipe(script: &str) -> Option<Recipe> {
    Some(match script {
        "Adaptive" => adaptive,
        "AttackSpeed" => attack_speed,
        "CDRScaling" => haste,
        "MovementSpeed" => move_speed,
        "HealthScaling" => health_by_level,
        "Health" => health,
        "Tenacity" => tenacity,
        _ => return None,
    })
}

fn sheet(sources: &Sources, id: u32, node: &Json, findings: &mut Vec<Finding>) -> ShardSheet {
    let script = node.get("mPerkName").and_then(Json::as_str).unwrap_or_default();
    let key = node.get("mDisplayNameLocalizationKey").and_then(Json::as_str);
    let name = key.and_then(|key| sources.strings.get(key)).unwrap_or(script).to_string();
    let record = Record::perk(node);
    let text = runes::tooltip(sources, node);
    let used = RefCell::new(BTreeSet::new());
    let mut out = Out::default();
    match recipe(script) {
        Some(recipe) => run(Subject { record: &record, name: &name, text: &text }, &used, &mut out, &recipe),
        None => out.unresolved(&name, "a new shard nobody wrote down"),
    }
    findings.extend(detect::loose(&name, &text, &record, &used.into_inner(), &out.pieces));
    ShardSheet { id, name, pieces: out.pieces, unresolved: out.unresolved }
}

pub fn read(sources: &Sources, findings: &mut Vec<Finding>) -> Vec<ShardSheet> {
    let records: BTreeMap<u32, &Json> = runes::records(&sources.perks);
    let listed = sources.app_runes.get("shards").and_then(Json::as_array);
    let mut sheets = Vec::new();
    for shard in listed.into_iter().flatten() {
        let id = shard.get("id").and_then(Json::as_u64).and_then(|v| u32::try_from(v).ok());
        let Some(id) = id else { continue };
        match records.get(&id) {
            Some(node) => sheets.push(sheet(sources, id, node, findings)),
            None => findings.push(Finding::new(&id.to_string(), "the game files hold no record for this shard")),
        }
    }
    sheets.sort_by_key(|sheet| sheet.id);
    sheets
}
