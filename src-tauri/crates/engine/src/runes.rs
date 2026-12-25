//! Rune guide: curated tips for every keystone (how to use it, how to play against it) and the
//! keystones of the enemies: the real ones from the running match, or in Draft and on the
//! loading screen the keystone a champion of that class typically plays, predicted with the
//! same presets the player's own rune page comes from (loadout).

use std::collections::BTreeMap;

use gamedata::{Champion, Rune};
use serde::{Deserialize, Serialize};

use crate::builds::class_of;
use crate::knowledge::KEYSTONE_TIPS;
use crate::loadout::typical_keystone;
use crate::{Db, EngineError, Field};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct KeystoneTip {
    pub id: u32,
    #[serde(rename = "use")]
    pub how_to_use: String,
    pub watch: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct EnemyKeystone {
    pub champion_id: String,
    pub role: Option<String>,
    pub keystone: Option<f64>,
    pub predicted: bool,
    pub watch: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuideEnemy {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub champion_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub role: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub keystone: Field<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RuneGuideQuery {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub keystones: Field<Vec<Option<f64>>>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    pub enemies: Field<Vec<Option<GuideEnemy>>>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct RuneGuide {
    #[cfg_attr(test, ts(type = "Record<number, KeystoneTip>"))]
    pub tips: BTreeMap<u32, KeystoneTip>,
    pub enemies: Vec<EnemyKeystone>,
}

// The keystone rune (first row of a tree) with this id.
fn keystone_by_id(db: &Db, id: Option<f64>) -> Result<Option<&Rune>, EngineError> {
    for tree in &db.runes().trees {
        let row = tree.slots.first().ok_or(EngineError::IncompleteRunes)?;
        if let Some(found) = row.iter().find(|r| id == Some(f64::from(r.id))) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// Keys for a keystone with curated tips; None for anything else.
pub fn keystone_tip(db: &Db, id: Option<f64>) -> Result<Option<KeystoneTip>, EngineError> {
    let tipped = keystone_by_id(db, id)?.filter(|k| KEYSTONE_TIPS.contains(&k.key.as_str()));
    Ok(tipped.map(|keystone| KeystoneTip {
        id: keystone.id,
        how_to_use: format!("rune.use.{}", keystone.key),
        watch: format!("rune.watch.{}", keystone.key),
    }))
}

/// The keystone a champion typically plays in the role (its main position when unknown); None
/// for an unknown champion or without rune data.
pub fn predict_keystone(db: &Db, champion: Option<&Champion>, role: Option<&str>) -> Result<Option<u32>, EngineError> {
    let Some(champion) = champion else { return Ok(None) };
    let given = role.filter(|role| !role.is_empty());
    let position = given.or_else(|| champion.positions.first().map(String::as_str));
    typical_keystone(db, class_of(champion, position), position, Some(champion))
}

fn enemy_keystone(db: &Db, enemy: &GuideEnemy, champion: &Champion) -> Result<EnemyKeystone, EngineError> {
    let played = enemy.keystone.value().copied();
    let real = keystone_by_id(db, played)?.and(played);
    let role = enemy.role.value().map(String::as_str).filter(|role| !role.is_empty());
    // A keystone numbered 0 counts as none.
    let keystone = match real.filter(|&id| id != 0.0) {
        Some(id) => Some(id),
        None => predict_keystone(db, Some(champion), role)?.map(f64::from),
    };
    let tip = keystone_tip(db, keystone)?;
    Ok(EnemyKeystone {
        champion_id: champion.id.clone(),
        role: role.map(str::to_string),
        keystone,
        predicted: real.is_none_or(|id| id == 0.0),
        watch: tip.map(|tip| tip.watch),
    })
}

/// Each known enemy with its keystone: the real one when it is a keystone of the database,
/// otherwise the predicted one.
pub fn enemy_keystones(db: &Db, enemies: &[Option<GuideEnemy>]) -> Result<Vec<EnemyKeystone>, EngineError> {
    let mut out = Vec::new();
    for enemy in enemies.iter().flatten() {
        let id = enemy.champion_id.value().filter(|id| !id.is_empty());
        if let Some(champion) = id.and_then(|id| db.champion(id)) {
            out.push(enemy_keystone(db, enemy, champion)?);
        }
    }
    Ok(out)
}

/// The tips for the keystones the caller shows and the enemies' keystones.
pub fn rune_guide(db: &Db, query: &RuneGuideQuery) -> Result<RuneGuide, EngineError> {
    let list = |what| Err(EngineError::MissingValue(what));
    let keystones = match &query.keystones {
        Field::Absent => &[][..],
        Field::Null => return list("keystones"),
        Field::Value(keystones) => keystones,
    };
    let mut tips = BTreeMap::new();
    for &id in keystones {
        if let Some(tip) = keystone_tip(db, id)? {
            tips.insert(tip.id, tip);
        }
    }
    let enemies = match &query.enemies {
        Field::Absent => &[][..],
        Field::Null => return list("enemies"),
        Field::Value(enemies) => enemies,
    };
    Ok(RuneGuide { tips, enemies: enemy_keystones(db, enemies)? })
}
