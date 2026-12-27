//! A build with nothing recommended in it yet: who it is for and against. `plan` fills it.

use gamedata::Champion;

use crate::{Build, BuildRequest, Db, EngineError, Field, SkillOrder, Spells};

pub struct Setup<'a> {
    champion: &'a Champion,
    enemy: Option<&'a str>,
    role: Option<&'a str>,
}

impl<'a> Setup<'a> {
    pub fn of(db: &'a Db, req: &'a BuildRequest) -> Result<Self, EngineError> {
        let champion = db.champion(&req.champion_id).ok_or_else(|| EngineError::UnknownChampion(req.champion_id.clone()))?;
        let named = |text: &'a Option<String>| text.as_deref().filter(|text| !text.is_empty());
        let role = named(&req.role).or_else(|| champion.positions.first().map(String::as_str));
        Ok(Setup { champion, enemy: named(&req.enemy_id), role })
    }

    pub fn build(&self) -> Build {
        Build {
            champion_id: self.champion.id.clone(),
            enemy_id: self.enemy.map(str::to_string),
            role: self.role.map(str::to_string),
            starters: Vec::new(),
            boots: None,
            core: Vec::new(),
            later: Vec::new(),
            situational: Vec::new(),
            full: Vec::new(),
            order: Vec::new(),
            runes: None,
            spells: Spells::default(),
            skills: SkillOrder::default(),
            next: Field::Absent,
        }
    }
}
