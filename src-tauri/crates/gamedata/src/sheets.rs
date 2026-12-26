//! The files of a database that only the simulation reads: the two of sheets and the tables worked
//! out from them. They are not sent to the windows, and the app's TypeScript types say nothing of
//! them.

use std::collections::BTreeMap;

use crate::kit::Kit;

/// Every champion's combat sheet (`Kits`).
pub const KITS_FILE: &str = "kits.json";
/// The sheets of items, runes, shards and summoner spells (`gear::Gear`).
pub const GEAR_FILE: &str = "gear.json";
/// What each champion usually buys and brings (`coach::Typical`), worked out from the sheets.
pub const TYPICAL_FILE: &str = "typical.json";
/// What every pair of champions comes to in a draft (`coach::draft::DraftTable`), by those builds.
pub const DRAFT_FILE: &str = "draft.json";

/// kits.json: each champion's sheet under `kit_key` of its id.
pub type Kits = BTreeMap<String, Kit>;

/// The game names a champion's folder, and so its sheet, by the id in lower case.
pub fn kit_key(champion_id: &str) -> String {
    champion_id.to_ascii_lowercase()
}
