//! The game's record of a champion (<alias>.bin.json): base stats, the shop's scores, how its
//! spells rank up and the picture of its passive.

use std::collections::HashMap;

use serde::de::Error as _;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Error, Result, Value};

use super::stats::{numbers, Numbers};

/// One row the tooltip shows as growing with the ranks.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelRow {
    /// The string that names the row, when it is not the usual one of its kind.
    pub name_override: Option<String>,
    #[serde(rename = "type", default)]
    pub kind: String,
}

/// A number of a spell by rank, the first entry being rank 0. The file leaves the numbers out when
/// all are zero.
#[derive(Deserialize)]
pub struct SpellValue {
    pub name: String,
    #[serde(default)]
    pub values: Vec<f64>,
}

/// The numbers and formulas the texts of a spell name.
#[derive(Default, Deserialize)]
pub struct SpellNumbers {
    #[serde(rename = "DataValues", default)]
    pub values: Vec<SpellValue>,
    #[serde(rename = "mSpellCalculations", default)]
    pub calculations: serde_json::Map<String, Value>,
}

#[derive(Deserialize)]
struct Spell {
    #[serde(rename = "mSpell")]
    spell: Option<SpellNumbers>,
}

pub struct SpellRecord {
    /// The script name, which also names the spell's icon.
    pub name: String,
    pub max_rank: u32,
    pub rows: Vec<LevelRow>,
    /// What the listed record says the spell spends, from the first rank on: the client's figure
    /// is 0 where the cost sits only here.
    pub cost: Vec<f64>,
}

pub struct ChampionRecord {
    pub stats: gamedata::OrderedMap<f64>,
    pub info: gamedata::OrderedMap<f64>,
    pub spells: Vec<SpellRecord>,
    /// The numbers of every spell of the file, by its script name in lower case: a cost line may
    /// name another spell's (Briar's abilities cost what her passive says).
    pub numbers: HashMap<String, SpellNumbers>,
    /// The kind of resource the champion spends: 0 (left out of the file) is mana.
    pub resource: u64,
    /// The path the game gives the passive's texture.
    pub passive_icon: String,
    /// The stat and score fields read as their default.
    pub absent: Vec<&'static str>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct LevelUp {
    #[serde(default, rename = "levelCount")]
    level_count: Option<u32>,
    #[serde(default)]
    elements: Vec<LevelRow>,
}

/// The entries of the file by their path in lower case: references differ in case from the keys.
struct Entries(HashMap<String, Box<RawValue>>);

impl Entries {
    fn value(&self, path: &str) -> Result<Value> {
        let raw = self.0.get(&path.to_lowercase()).ok_or_else(|| Error::custom(format!("the file has no {path}")))?;
        serde_json::from_str(raw.get())
    }
}

// An entry that is no spell, or does not read as one, has no numbers to give.
fn numbers_of_spells(entries: &Entries) -> HashMap<String, SpellNumbers> {
    let found = entries.0.iter().filter_map(|(path, raw)| {
        let spell = serde_json::from_str::<Spell>(raw.get()).ok()?.spell?;
        let name = path.rsplit('/').next().unwrap_or(path).to_string();
        Some((name, spell))
    });
    found.collect()
}

// The figure the interface is given stands over the one the spell spends.
fn cost(entry: &Value) -> Vec<f64> {
    let found = ["/mSpell/manaUiOverride", "/mSpell/mana"].iter().find_map(|at| entry.pointer(at)?.as_array());
    found.map(|ranks| ranks.iter().map(|rank| rank.as_f64().unwrap_or(0.0)).collect()).unwrap_or_default()
}

// The ranks the champion's own list gives, which differs from the spell's for champions whose
// spells rank otherwise (Jayce, Aphelios, Udyr).
fn listed_ranks(root: &Value, slot: usize) -> Option<u32> {
    let list = root.pointer("/SpellLevelUpInfoList/List")?.get(slot)?;
    let ranks = list.get("mRequirements")?.as_array()?.len();
    u32::try_from(ranks).ok().filter(|&ranks| ranks > 0)
}

fn spell(entries: &Entries, root: &Value, slot: usize, path: &str) -> Result<SpellRecord> {
    let entry = entries.value(path)?;
    let found = entry.pointer("/mSpell/mClientData/mTooltipData/mLists/LevelUp");
    let level: LevelUp = found.map(|level| serde_json::from_value(level.clone())).transpose()?.unwrap_or_default();
    let name = path.rsplit('/').next().unwrap_or(path).to_string();
    let max_rank = listed_ranks(root, slot).or(level.level_count);
    let max_rank = max_rank.ok_or_else(|| Error::custom(format!("spell {name} has no number of ranks")))?;
    Ok(SpellRecord { name, max_rank, rows: level.elements, cost: cost(&entry) })
}

pub fn champion_record(bytes: &[u8], alias: &str) -> Result<ChampionRecord> {
    // Not every entry is an object, so none is parsed before it is asked for.
    let file: HashMap<String, Box<RawValue>> = serde_json::from_slice(bytes)?;
    let entries = Entries(file.into_iter().map(|(path, raw)| (path.to_lowercase(), raw)).collect());
    let root = entries.value(&format!("Characters/{alias}/CharacterRecords/Root"))?;
    let Numbers { stats, info, absent } = numbers(&root)?;
    let paths =
        root.get("spells").and_then(Value::as_array).ok_or_else(|| Error::custom("the record lists no spells"))?;
    let spells = paths
        .iter()
        .enumerate()
        .map(|(slot, path)| spell(&entries, &root, slot, path.as_str().unwrap_or_default()))
        .collect::<Result<_>>()?;
    let passive_icon = root.get("passive1IconName").and_then(Value::as_str);
    let passive_icon = passive_icon.ok_or_else(|| Error::custom("the record has no passive1IconName"))?.to_string();
    let resource = root.pointer("/primaryAbilityResource/arType").and_then(Value::as_u64).unwrap_or(0);
    let numbers = numbers_of_spells(&entries);
    Ok(ChampionRecord { stats, info, spells, numbers, resource, passive_icon, absent })
}
