//! The game's item records (items.cdtb.bin.json) and its string tables: the parts that carry the
//! numbers and the texts of the item effects.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Deserialize;
use serde_json::{Map, Value};

use super::lenient;
use crate::Result;

/// One named number of an item. A value of 0 is left out of the file.
#[derive(Deserialize)]
pub struct DataValue {
    #[serde(rename = "mName")]
    pub name: String,
    #[serde(rename = "mValue", default)]
    pub value: f64,
}

#[derive(Default, Deserialize)]
pub struct ItemClient {
    /// The key of the tooltip the shop composes: stats, passives and actives in sections.
    #[serde(rename = "mShopTooltip")]
    pub shop_tooltip: Option<String>,
}

#[derive(Default, Deserialize)]
pub struct GameItem {
    #[serde(rename = "mDataValues", default)]
    pub data_values: Vec<DataValue>,
    /// Formulas by name, each tagged with its `__type`.
    #[serde(rename = "mItemCalculations", default)]
    pub calculations: Map<String, Value>,
    /// Texts that differ for melee and ranged owners.
    #[serde(rename = "StringCalculations", default)]
    pub string_calculations: Map<String, Value>,
    /// The values texts call `Effect1Amount`, `Effect2Amount`…
    #[serde(rename = "mEffectAmount", default)]
    pub effect_amount: Vec<f64>,
    #[serde(rename = "mItemDataClient", default)]
    pub client: ItemClient,
    /// The rest of the record: texts also name its stats ("FlatHPRegenMod").
    #[serde(flatten)]
    pub attributes: Map<String, Value>,
}

/// The share of its price the shop pays back for an item, which the game leaves out.
const SELL_BACK: f64 = 0.7;

impl GameItem {
    /// None when the record leaves the share out, which is then `sell_back`'s default.
    pub fn stated_sell_back(&self) -> Option<f64> {
        self.attributes.get("sellBackModifier").and_then(Value::as_f64)
    }

    pub fn sell_back(&self) -> f64 {
        // The game holds f32: the shortest digits of that are the number it means.
        self.stated_sell_back().map_or(SELL_BACK, |share| (share as f32).to_string().parse().unwrap_or(share))
    }

    /// Kept out of every shop, whatever the map lists.
    pub fn hidden(&self) -> bool {
        let availability = self.attributes.get("mItemDataAvailability");
        availability.and_then(|availability| availability.get("mHidefromAll")).and_then(Value::as_bool) == Some(true)
    }
}

/// items.cdtb.bin.json, whose records are parsed only when asked for: it holds far more than items.
#[derive(Deserialize)]
#[serde(transparent)]
pub struct ItemFile(lenient::Entries);

impl ItemFile {
    /// The groups nobody may hold two items of, as the game names them, each with its items.
    pub fn groups(&self) -> BTreeMap<String, BTreeSet<u32>> {
        #[derive(Deserialize)]
        struct Entry {
            #[serde(rename = "itemID")]
            id: Option<u32>,
            #[serde(rename = "mItemGroups", default)]
            groups: Vec<String>,
            #[serde(rename = "mMaxGroupOwnable")]
            most: Option<f64>,
        }
        let entries = self.0.iter().filter_map(|(key, raw)| Some((key, serde_json::from_str::<Entry>(raw.get()).ok()?)));
        let entries: Vec<(&String, Entry)> = entries.collect();
        let mut groups: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
        for (key, _) in entries.iter().filter(|(_, entry)| entry.most == Some(1.0)) {
            let members = entries.iter().filter(|(_, entry)| entry.groups.contains(key)).filter_map(|(_, entry)| entry.id);
            groups.insert(key.rsplit('/').next().unwrap_or(key).to_string(), members.collect());
        }
        groups
    }

    /// The records of the items with these ids; an id the file does not list has none. Records
    /// that do not read are left out as in other community files (see `lenient`).
    pub fn records(&self, url: &str, ids: &[&String], warnings: &mut Vec<String>) -> Result<HashMap<String, GameItem>> {
        let found = ids.iter().filter_map(|id| Some((*id, self.0.get(&format!("Items/{id}"))?)));
        let parsed = found.map(|(id, raw)| (id.clone(), serde_json::from_str(raw.get())));
        lenient::keep_readable("CommunityDragon items", url, parsed, warnings)
    }
}

/// The item records and each app language with the game's strings in it.
pub struct GameItems {
    /// Where the records came from, to name it when they do not read.
    pub url: String,
    pub file: ItemFile,
    pub strings: Vec<(&'static str, StringTable)>,
}

/// One language's strings, by key in lower case.
#[derive(Deserialize)]
pub struct StringTable {
    entries: HashMap<String, String>,
}

impl StringTable {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(&key.to_lowercase()).map(String::as_str)
    }

    /// Every string by its key, in no order.
    pub fn entries(&self) -> impl Iterator<Item = (&String, &String)> {
        self.entries.iter()
    }
}
