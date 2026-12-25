//! A champion's bin file: the character record and the spells it and its abilities point to.

use gamedata::kit::Slot;
use serde_json::{Map, Value as Json};

use super::names::same;
use super::spell::Spell;

#[derive(Clone, Copy, Debug)]
pub struct Records<'a> {
    pub alias: &'a str,
    map: &'a Map<String, Json>,
    pub root: &'a Json,
}

/// An `AbilityObject`: a root spell and the records that serve it (missiles, buffs, recasts).
#[derive(Clone, Debug)]
pub struct AbilityGroup<'a> {
    pub name: &'a str,
    pub spells: Vec<Spell<'a>>,
}

impl<'a> Records<'a> {
    pub fn read(alias: &'a str, file: &'a Json) -> Option<Self> {
        let map = file.as_object()?;
        let is_root = |key: &str| key.to_ascii_lowercase().ends_with("/characterrecords/root");
        let (_, root) = map.iter().find(|(key, _)| is_root(key))?;
        Some(Self { alias, map, root })
    }

    pub fn spell(&self, path: &str) -> Option<Spell<'a>> {
        let (key, record) = self.map.get_key_value(path)?;
        (record.get("__type").and_then(Json::as_str) == Some("SpellObject")).then(|| Spell::new(key, record))
    }

    /// A spell by the last part of its path, as cross references name it.
    pub fn named(&self, name: &str) -> Option<Spell<'a>> {
        let mut found = self.map.keys().filter(|path| same(path.rsplit('/').next().unwrap_or(path), name));
        found.find_map(|path| self.spell(path))
    }

    pub fn passive(&self) -> Option<Spell<'a>> {
        self.spell(self.root.get("mCharacterPassiveSpell")?.as_str()?)
    }

    /// Q, W, E and R.
    pub fn slots(&self) -> Vec<Spell<'a>> {
        let paths = self.root.get("spells").and_then(Json::as_array);
        paths.into_iter().flatten().filter_map(|path| self.spell(path.as_str()?)).collect()
    }

    pub fn groups(&self) -> Vec<AbilityGroup<'a>> {
        let paths = self.root.get("mAbilities").and_then(Json::as_array);
        let records = paths.into_iter().flatten().filter_map(|path| self.map.get(path.as_str()?));
        records
            .filter_map(|record| {
                let root = record.get("mRootSpell")?.as_str()?;
                let children = record.get("mChildSpells").and_then(Json::as_array).into_iter().flatten();
                let mut spells: Vec<Spell> = self.spell(root).into_iter().collect();
                spells.extend(children.filter_map(Json::as_str).filter(|c| *c != root).filter_map(|c| self.spell(c)));
                Some(AbilityGroup { name: record.get("mName")?.as_str()?, spells })
            })
            .collect()
    }

    /// The key `spell` belongs to: its own, or that of the ability it serves.
    pub fn key_of(&self, spell: &Spell) -> Option<(Slot, Spell<'a>)> {
        let family = self.family(*spell);
        let keys = [Slot::Q, Slot::W, Slot::E, Slot::R].into_iter().zip(self.slots());
        let passive = self.passive().map(|passive| (Slot::P, passive));
        let mut keys = keys.chain(passive).collect::<Vec<_>>();
        // The spell itself says more than another record of its ability.
        keys.sort_by_key(|(_, key)| key.path != spell.path);
        keys.into_iter().find(|(_, key)| family.iter().any(|own| own.path == key.path))
    }

    /// The records that serve `spell`, the spell itself first.
    pub fn family(&self, spell: Spell<'a>) -> Vec<Spell<'a>> {
        let group = self.groups().into_iter().find(|g| g.spells.iter().any(|s| s.path == spell.path));
        let mut family = vec![spell];
        family.extend(group.into_iter().flat_map(|g| g.spells).filter(|s| s.path != spell.path));
        family
    }
}
