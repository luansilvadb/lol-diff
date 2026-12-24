//! Rune presets resolved against the Data Dragon rune trees: a renamed or removed rune falls
//! back to the first one in its row.

use gamedata::{Champion, Rune, RuneTree};

use super::presets::{role_preset, RunePreset};
use crate::{BuildClass, Db, EngineError, RunePage};

fn pick(row: Option<&Vec<Rune>>, name: &str) -> Result<u32, EngineError> {
    let row = row.ok_or(EngineError::IncompleteRunes)?;
    let rune = row.iter().find(|r| r.name_en == name).or_else(|| row.first());
    rune.map(|r| r.id).ok_or(EngineError::IncompleteRunes)
}

fn tree_named<'a>(trees: &'a [RuneTree], name: &str) -> Option<&'a RuneTree> {
    trees.iter().find(|t| t.name_en == name).or_else(|| trees.first())
}

pub fn resolve_runes(db: &Db, p: &RunePreset) -> Result<Option<RunePage>, EngineError> {
    let trees = &db.runes().trees;
    let Some(tree) = tree_named(trees, p.tree) else { return Ok(None) };
    let other = |t: &&RuneTree| t.id != tree.id;
    let sub = trees.iter().find(|t| t.name_en == p.sub && other(t)).or_else(|| trees.iter().find(other));
    let Some(sub) = sub else { return Ok(None) };
    let mut perks = vec![pick(tree.slots.first(), p.keystone)?];
    for (row, name) in (1..).zip(p.rows) {
        perks.push(pick(tree.slots.get(row), name)?);
    }
    let mut used: Vec<usize> = Vec::new();
    for name in p.sub_runes {
        let holds = |(at, row): &(usize, &Vec<Rune>)| *at > 0 && !used.contains(at) && row.iter().any(|r| r.name_en == name);
        if let Some((at, row)) = sub.slots.iter().enumerate().find(holds) {
            used.push(at);
            perks.push(pick(Some(row), name)?);
        }
    }
    for (at, row) in sub.slots.iter().enumerate().skip(1) {
        if perks.len() >= 6 {
            break;
        }
        if !used.contains(&at) {
            used.push(at);
            perks.push(row.first().ok_or(EngineError::IncompleteRunes)?.id);
        }
    }
    perks.extend(p.shards);
    Ok(Some(RunePage { primary_style_id: tree.id, sub_style_id: sub.id, selected_perk_ids: perks }))
}

/// The keystone a champion of this class typically plays in the role (the preset without
/// matchup tweaks), resolved like the full page; None without rune data.
pub fn typical_keystone(
    db: &Db,
    cls: BuildClass,
    role: Option<&str>,
    champ: Option<&Champion>,
) -> Result<Option<u32>, EngineError> {
    let preset = role_preset(cls, role, champ);
    let Some(tree) = tree_named(&db.runes().trees, preset.tree) else { return Ok(None) };
    pick(tree.slots.first(), preset.keystone).map(Some)
}
