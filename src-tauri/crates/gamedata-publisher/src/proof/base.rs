//! One database as the proof reads it. A record whose sheet does not read with this code's types
//! is left out of the fight and judged by what it says alone, so that an older published database
//! can still be compared.

use std::collections::{BTreeMap, HashMap};

use fighters::{prepare, LeftOut, Person, Prepared, Sheets};
use gamedata::gear::{Gear, ItemSheet, RuneSheet};
use gamedata::{kit_key, Champion, DbTexts, Item, Kits, RuneData};
use gamedata_kits::Said;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use super::Kind;
use crate::validate::Database;

/// What the proof reads of a database.
pub struct Parts<'a> {
    pub champions: &'a [Champion],
    pub items: &'a [Item],
    pub runes: &'a RuneData,
    pub english: &'a DbTexts,
    pub kits: &'a Value,
    pub gear: &'a Value,
}

impl<'a> Parts<'a> {
    /// None for a database without English texts.
    pub fn of(db: &'a Database) -> Option<Self> {
        let (_, english) = db.texts.iter().find(|(lang, _)| *lang == "en")?;
        let (champions, items, runes) = (&db.champions, &db.items, &db.runes);
        Some(Self { champions, items, runes, english, kits: &db.kits, gear: &db.gear })
    }
}

/// The full tooltips of the champions, by `kit_key`, where whoever asks has the game's files.
pub type Words = BTreeMap<String, Vec<Said>>;

/// The champions that try an item out: between them nearly nothing of a sheet stays untouched.
const HANDS: usize = 4;

pub struct Base<'a> {
    pub(super) parts: Parts<'a>,
    pub words: &'a Words,
    sheets: Sheets,
}

// One by one: a sheet of another reading must not keep the others out of the fight.
fn each<T: DeserializeOwned>(gear: &Value, kind: &str) -> Vec<T> {
    let all = gear.get(kind).and_then(Value::as_array).into_iter().flatten();
    all.filter_map(|one| T::deserialize(one).ok()).collect()
}

fn sheets(parts: &Parts) -> Sheets {
    let kits = parts.kits.as_object().into_iter().flatten();
    let kits: Kits = kits.filter_map(|(key, kit)| Some((key.clone(), Deserialize::deserialize(kit).ok()?))).collect();
    let patch = parts.gear.get("patch").and_then(Value::as_str).unwrap_or_default().to_string();
    let (items, runes) = (each::<ItemSheet>(parts.gear, "items"), each::<RuneSheet>(parts.gear, "runes"));
    let gear = Gear { patch, items, runes, shards: each(parts.gear, "shards"), spells: each(parts.gear, "spells") };
    Sheets::new(parts.champions, kits, gear)
}

/// At the last level, with every key learnt and allies around: what is left out then always is.
fn person(champion: &str) -> Person {
    Person { champion: champion.to_string(), level: 18, minute: 30.0, alone: false, ..Person::default() }
}

impl<'a> Base<'a> {
    pub fn new(parts: Parts<'a>, words: &'a Words) -> Self {
        let sheets = sheets(&parts);
        Self { parts, words, sheets }
    }

    pub fn parts(&self) -> &Parts<'a> {
        &self.parts
    }

    pub(super) fn kit(&self, champion: &str) -> Option<&Value> {
        self.parts.kits.get(kit_key(champion))
    }

    pub(super) fn sheet(&self, kind: Kind, id: u32) -> Option<&Value> {
        let list = if kind == Kind::Rune { "runes" } else { "items" };
        let all = self.parts.gear.get(list).and_then(Value::as_array)?;
        all.iter().find(|sheet| sheet.get("id").and_then(Value::as_u64) == Some(u64::from(id)))
    }

    /// The fighter a champion's sheet makes, when it makes one.
    pub(super) fn fighter(&self, champion: &str) -> Option<Prepared<'_>> {
        prepare(&self.sheets, &person(champion))
    }

    /// Owners of different kinds, picked by what they are and never by name.
    fn hands(&self) -> Vec<Prepared<'_>> {
        let mut kinds: HashMap<(String, String), &str> = HashMap::new();
        let mut champions: Vec<&Champion> = self.parts.champions.iter().collect();
        champions.sort_by(|a, b| a.id.cmp(&b.id));
        for champion in champions {
            let kind = (format!("{:?}", champion.damage_type), champion.attack_type.clone());
            kinds.entry(kind).or_insert(&champion.id);
        }
        let mut owners: Vec<&str> = kinds.into_values().collect();
        owners.sort_unstable();
        owners.into_iter().take(HANDS).filter_map(|id| self.fighter(id)).collect()
    }

    /// What the fight leaves out of an item in the hands of any owner.
    pub(super) fn item_left_out(&self, id: u32) -> Vec<LeftOut> {
        let mut all: Vec<LeftOut> = Vec::new();
        for left in self.hands().iter().flat_map(|owner| owner.item_left_out(id)) {
            if !all.contains(&left) {
                all.push(left);
            }
        }
        all
    }

    /// The records of one kind, each id with its name.
    pub fn ids(&self, kind: Kind) -> Vec<(String, String)> {
        match kind {
            Kind::Champion => self.parts.champions.iter().map(|c| (c.id.clone(), c.id.clone())).collect(),
            Kind::Item => self.parts.items.iter().map(|i| (i.id.to_string(), i.name_en.clone())).collect(),
            Kind::Rune => {
                let trees = self.parts.runes.trees.iter();
                let runes = trees.flat_map(|tree| tree.slots.iter().flatten());
                runes.map(|r| (r.id.to_string(), r.name_en.clone())).collect()
            }
        }
    }
}
