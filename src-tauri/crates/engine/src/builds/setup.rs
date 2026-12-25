//! Who a build is for and against, and all of it but the items.

use gamedata::Champion;

use super::class_of::class_of;
use super::item_style::item_style;
use super::threats::{analyze_threats, threat_lines};
use crate::attributes::ItemNumbers;
use crate::js::truthy;
use crate::live::{apply_enemy_items, enemy_defence, threat_weights};
use crate::loadout::recommend_loadout;
use crate::{Build, BuildClass, BuildRequest, Db, EngineError, Field, ItemStyle, JsMap, Threats};

pub struct Setup<'a> {
    pub champion: &'a Champion,
    pub laner: Option<&'a Champion>,
    pub role: Option<&'a str>,
    pub cls: BuildClass,
    // The class, unless the champion's own kit builds otherwise.
    pub style: ItemStyle,
    pub threats: Threats,
    // How dangerous each enemy is right now, by champion id.
    weights: JsMap<f64>,
}

// The threats of a request: static champion traits, then what the match shows.
fn threats_of(db: &Db, req: &BuildRequest, laner: Option<&Champion>, weights: &JsMap<f64>) -> Result<Threats, EngineError> {
    let ids = req.enemy_ids.value().into_iter().flatten().flatten();
    let enemies: Vec<&Champion> = ids.filter(|id| !id.is_empty()).filter_map(|id| db.champion(id)).collect();
    let weight_of = |e: &Champion| weights.get(&e.id).copied().filter(|&w| truthy(w)).unwrap_or(1.0);
    let t = apply_enemy_items(db, analyze_threats(laner, &enemies, weight_of), req.enemy_items.value(), weights)?;
    let allies = req.ally_items.value().into_iter().flat_map(JsMap::values).flatten().flatten();
    let ally_grievous = allies.filter_map(|&id| db.item_of(id)).any(|item| item.flag("grievous"));
    Ok(Threats { defence: enemy_defence(db, req), ally_grievous: Some(ally_grievous), ..t })
}

impl<'a> Setup<'a> {
    pub fn of(db: &'a Db, req: &'a BuildRequest) -> Result<Self, EngineError> {
        let champion = db.champion(&req.champion_id).ok_or_else(|| EngineError::UnknownChampion(req.champion_id.clone()))?;
        let asked = req.role.value().filter(|role| !role.is_empty());
        let role = asked.or_else(|| champion.positions.first()).map(String::as_str);
        let laner = req.enemy_id.value().filter(|id| !id.is_empty()).and_then(|id| db.champion(id));
        let cls = class_of(champion, role);
        let weights = threat_weights(db, req.enemy_stats.value(), req.enemy_items.value());
        let threats = threats_of(db, req, laner, &weights)?;
        Ok(Setup { champion, laner, role, cls, style: item_style(champion, cls, role), threats, weights })
    }

    /// The build with nothing to buy yet.
    pub fn build(&self, db: &Db, req: &BuildRequest) -> Result<Build, EngineError> {
        let loadout = recommend_loadout(db, self.champion, self.cls, self.role, self.laner, &self.threats)?;
        Ok(Build {
            champion_id: self.champion.id.clone(),
            enemy_id: req.enemy_id.value().filter(|id| !id.is_empty()).cloned(),
            role: self.role.map(str::to_string),
            cls: self.cls,
            style: self.style,
            threats: threat_lines(&self.threats, &self.weights),
            starters: Vec::new(),
            boots: None,
            core: Vec::new(),
            later: Vec::new(),
            situational: Vec::new(),
            full: Vec::new(),
            order: Vec::new(),
            runes: loadout.runes,
            spells: loadout.spells,
            skills: loadout.skills,
            next: Field::Absent,
        })
    }
}
