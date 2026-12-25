//! One `SpellObject` of a champion's records.

use gamedata::kit::Slot;
use serde_json::Value as Json;

use super::names::same;

#[derive(Clone, Copy, Debug)]
pub struct Spell<'a> {
    /// The last part of the record's path: "AhriQ".
    pub name: &'a str,
    pub path: &'a str,
    record: &'a Json,
}

impl<'a> Spell<'a> {
    pub fn new(path: &'a str, record: &'a Json) -> Self {
        Self { name: path.rsplit('/').next().unwrap_or(path), path, record }
    }

    /// A field of `mSpell`.
    pub fn field(&self, key: &str) -> Option<&'a Json> {
        self.record.get("mSpell")?.get(key)
    }

    pub fn number(&self, key: &str) -> Option<f64> {
        self.field(key)?.as_f64()
    }

    /// A list of numbers such as `cooldownTime`.
    pub fn list(&self, key: &str) -> Vec<f64> {
        let list = self.field(key).and_then(Json::as_array);
        list.map(|values| values.iter().filter_map(Json::as_f64).collect()).unwrap_or_default()
    }

    /// Cooldowns, costs and ranges come twice: a wrapper the game reads and a legacy list that
    /// is often stale. The wrapper wins; it may hold one value for every rank.
    pub fn current(&self, wrapper: &str, legacy: &str) -> Vec<f64> {
        let Some(found) = self.field(wrapper) else {
            return self.list(legacy);
        };
        let values = found.get("values").and_then(Json::as_array);
        match (values, found.get("{0a3e0478}").and_then(Json::as_f64)) {
            (Some(values), _) => values.iter().filter_map(Json::as_f64).collect(),
            (None, Some(single)) => vec![single],
            (None, None) => self.list(legacy),
        }
    }

    fn data_entries(&self) -> impl Iterator<Item = (&'a str, &'a Json)> {
        let list = self.field("DataValues").and_then(Json::as_array).map_or(&[][..], Vec::as_slice);
        list.iter().filter_map(|entry| Some((entry.get("name")?.as_str()?, entry)))
    }

    pub fn data_names(&self) -> impl Iterator<Item = &'a str> {
        self.data_entries().map(|(name, _)| name)
    }

    /// A data value by rank, rank 0 (not learned) first.
    pub fn data(&self, name: &str) -> Option<Vec<f64>> {
        let (_, entry) = self.data_entries().find(|(key, _)| same(key, name))?;
        let values = entry.get("values").and_then(Json::as_array);
        // The game leaves the list out when every value is 0.
        Some(values.map_or(vec![0.0], |v| v.iter().filter_map(Json::as_f64).collect()))
    }

    /// The `n`th of the older `mEffectAmount` numbers, counted from 1, by rank.
    pub fn effect(&self, n: usize) -> Option<Vec<f64>> {
        let entry = self.field("mEffectAmount")?.as_array()?.get(n.checked_sub(1)?)?;
        let values = entry.get("value")?.as_array()?;
        Some(values.iter().filter_map(Json::as_f64).collect())
    }

    pub fn calculations(&self) -> impl Iterator<Item = (&'a String, &'a Json)> {
        self.field("mSpellCalculations").and_then(Json::as_object).into_iter().flatten()
    }

    pub fn calculation(&self, name: &str) -> Option<&'a Json> {
        self.calculations().find(|(key, _)| same(key, name)).map(|(_, value)| value)
    }

    pub fn tags(&self) -> impl Iterator<Item = &'a str> {
        let tags = self.field("mSpellTags").and_then(Json::as_array);
        tags.into_iter().flatten().filter_map(Json::as_str)
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags().any(|found| found == tag)
    }

    /// The string key of the tooltip part `key` ("keyTooltip").
    pub fn string_key(&self, key: &str) -> Option<&'a str> {
        self.field("mClientData")?.get("mTooltipData")?.get("mLocKeys")?.get(key)?.as_str()
    }

    /// How many ranks it has as the key of `slot`.
    pub fn ranks(&self, slot: Slot) -> u8 {
        match (slot, self.listed_ranks()) {
            (Slot::P, _) => 1,
            (_, Some(listed)) if listed > 0 => listed,
            (Slot::R, _) => 3,
            _ => 5,
        }
    }

    /// How many ranks the tooltip's level-up list shows.
    pub fn listed_ranks(&self) -> Option<u8> {
        let list = self.field("mClientData")?.get("mTooltipData")?.get("mLists")?.get("LevelUp")?;
        u8::try_from(list.get("levelCount")?.as_u64()?).ok()
    }

    pub fn targeting(&self) -> Option<&'a str> {
        self.field("mTargetingTypeData")?.get("__type")?.as_str()
    }
}
