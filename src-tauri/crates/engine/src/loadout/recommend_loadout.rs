//! Rune page, summoner spells and skill order for a champion class and the enemy threats.

use gamedata::Champion;

use super::presets::tune;
use super::rune_pages::resolve_runes;
use super::skills::{pick_spells, skill_order};
use crate::{BuildClass, Db, EngineError, Loadout, RecommendedRunes, Spells, Threats};

pub fn recommend_loadout(
    db: &Db,
    champ: &Champion,
    cls: BuildClass,
    role: Option<&str>,
    laner: Option<&Champion>,
    threats: &Threats,
) -> Result<Loadout, EngineError> {
    let tuned = tune(cls, role, laner, threats, Some(champ));
    let page = if db.runes().trees.is_empty() { None } else { resolve_runes(db, &tuned.p)? };
    let runes = page.map(|page| RecommendedRunes {
        primary_style_id: page.primary_style_id,
        sub_style_id: page.sub_style_id,
        selected_perk_ids: page.selected_perk_ids,
        reasons: tuned.reasons.iter().map(|reason| reason.to_string()).collect(),
    });
    let pick = pick_spells(cls, role, laner, threats);
    let id_of = |key: &str| db.summoners().iter().rev().find(|s| s.key == key).map(|s| s.id);
    let spells = Spells { ids: pick.spells.iter().filter_map(|&key| id_of(key)).collect(), reason: pick.reason.to_string() };
    Ok(Loadout { runes, spells, skills: skill_order(champ, cls, role) })
}
