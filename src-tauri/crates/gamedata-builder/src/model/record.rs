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

pub struct SpellRecord {
    /// The script name, which also names the spell's icon.
    pub name: String,
    pub max_rank: u32,
    pub rows: Vec<LevelRow>,
}

pub struct ChampionRecord {
    pub stats: gamedata::OrderedMap<f64>,
    pub info: gamedata::OrderedMap<f64>,
    pub spells: Vec<SpellRecord>,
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
    Ok(SpellRecord { name, max_rank, rows: level.elements })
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
    Ok(ChampionRecord { stats, info, spells, passive_icon, absent })
}
