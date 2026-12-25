//! The numbers one item, rune or spell record holds, found by name the way the game does: without
//! case, and by the name's hash where the file kept only that.

use std::collections::BTreeMap;

use serde_json::Value as Json;

#[derive(Debug, Default)]
pub struct Record {
    values: BTreeMap<String, f64>,
    calcs: BTreeMap<String, Json>,
    /// `mEffectAmount`, which tooltips name `Effect1Amount`, `Effect2Amount`...
    effects: Vec<f64>,
}

/// The game's name hash, 32-bit FNV-1a of the lower-case name.
pub fn hashed(name: &str) -> String {
    let hash = name.to_lowercase().bytes().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    format!("{{{hash:08x}}}")
}

fn object<'a>(node: &'a Json, key: &str) -> impl Iterator<Item = (&'a String, &'a Json)> {
    node.get(key).and_then(Json::as_object).into_iter().flatten()
}

fn array<'a>(node: &'a Json, key: &str) -> &'a [Json] {
    node.get(key).and_then(Json::as_array).map_or(&[], Vec::as_slice)
}

// Either side may be hashed: the name asked for, or the name the file kept.
fn find<'a, T>(map: &'a BTreeMap<String, T>, name: &str) -> Option<&'a T> {
    let name = name.to_lowercase();
    let direct = map.get(&name).or_else(|| map.get(&hashed(&name)));
    direct.or_else(|| {
        let asked = name.starts_with('{');
        map.iter().find(|(known, _)| asked && hashed(known) == name).map(|(_, value)| value)
    })
}

// The files keep numbers as `f32`; six places drop the noise of reading them back.
fn number(value: Option<&Json>) -> f64 {
    let raw = value.and_then(Json::as_f64).unwrap_or(0.0);
    (raw * 1e6).round() / 1e6
}

impl Record {
    fn add_value(&mut self, name: &str, value: f64) {
        self.values.insert(name.to_lowercase(), value);
    }

    fn add_calcs<'a>(&mut self, calcs: impl Iterator<Item = (&'a String, &'a Json)>) {
        self.calcs.extend(calcs.map(|(name, calc)| (name.to_lowercase(), calc.clone())));
    }

    pub fn item(node: &Json) -> Self {
        let mut record = Self::default();
        for data in array(node, "mDataValues") {
            if let Some(name) = data.get("mName").and_then(Json::as_str) {
                record.add_value(name, number(data.get("mValue")));
            }
        }
        record.effects = array(node, "mEffectAmount").iter().map(|v| number(Some(v))).collect();
        record.add_calcs(object(node, "mItemCalculations"));
        record
    }

    pub fn perk(node: &Json) -> Self {
        let mut record = Self::default();
        let empty = Json::Null;
        let data = node.pointer("/mScript/mSpellScriptData").unwrap_or(&empty);
        for (name, value) in object(data, "mEffectAmount") {
            record.add_value(name, number(Some(value)));
        }
        record.add_calcs(object(data, "mCalculations"));
        record
    }

    pub fn spell(node: &Json) -> Self {
        let mut record = Self::default();
        let empty = Json::Null;
        let spell = node.get("mSpell").unwrap_or(&empty);
        for data in array(spell, "DataValues") {
            if let Some(name) = data.get("name").and_then(Json::as_str) {
                record.add_value(name, number(data.get("values").and_then(|v| v.get(0))));
            }
        }
        record.effects = array(spell, "mEffectAmount").iter().map(|v| number(v.pointer("/value/0"))).collect();
        record.add_calcs(object(spell, "mSpellCalculations"));
        record
    }

    /// Takes the numbers of another record, for an effect that hands out something with its own.
    pub fn borrow(&mut self, other: Self) {
        self.values.extend(other.values);
        self.calcs.extend(other.calcs);
    }

    /// The same, keeping what this record already has; a calculation of the later form wins, as
    /// its own name says it is the upgraded one.
    pub fn borrow_missing(&mut self, other: Self) {
        for (name, value) in other.values {
            self.values.entry(name).or_insert(value);
        }
        self.calcs.extend(other.calcs);
    }

    pub fn value(&self, name: &str) -> Option<f64> {
        find(&self.values, name).copied()
    }

    pub fn calc(&self, name: &str) -> Option<&Json> {
        find(&self.calcs, name)
    }

    /// 1-based, like the tooltips' `Effect1Amount`.
    pub fn effect(&self, index: usize) -> Option<f64> {
        index.checked_sub(1).and_then(|i| self.effects.get(i)).copied()
    }

    /// Lower-case names of the values that are not zero.
    pub fn value_names(&self) -> impl Iterator<Item = &str> {
        self.values.iter().filter(|(_, v)| **v != 0.0).map(|(k, _)| k.as_str())
    }
}
