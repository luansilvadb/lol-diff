//! The files of a database that only the engine reads: the two of sheets, the table and the list
//! worked out from them and the two counted from real matches. They are not sent to the windows, and the app's
//! TypeScript types say nothing of them.

use std::collections::BTreeMap;

use crate::kit::Kit;

/// Every champion's combat sheet (`Kits`).
pub const KITS_FILE: &str = "kits.json";
/// The sheets of items, runes, shards and summoner spells (`gear::Gear`).
pub const GEAR_FILE: &str = "gear.json";
/// What each champion usually buys and brings (`coach::Typical`), worked out from the sheets.
pub const TYPICAL_FILE: &str = "typical.json";
/// How strong each champion is in each lane in real matches (`coach::draft::Strength`), as it is
/// kept with the code.
pub const STRENGTH_FILE: &str = "strength.json";
/// What real players have tried with each champion (`coach::tested::Tested`), as it is kept with
/// the code. `TYPICAL_FILE` is made by it and carries it along: that is where the app reads it.
pub const TESTED_FILE: &str = "tested.json";
/// How strong each champion is in each lane by the engine alone (`coach::force::Force`), as it is
/// kept with the code. A base without it is whole: the app has no such list to show, and that is all.
pub const FORCE_FILE: &str = "force.json";
/// What was counted from real matches. A base without one of these is incomplete: the app would
/// recommend without the rules they bring, and nothing on screen would tell.
pub const COUNTED_FILES: [&str; 2] = [STRENGTH_FILE, TESTED_FILE];

/// kits.json: each champion's sheet under `kit_key` of its id.
pub type Kits = BTreeMap<String, Kit>;

/// The game names a champion's folder, and so its sheet, by the id in lower case.
pub fn kit_key(champion_id: &str) -> String {
    champion_id.to_ascii_lowercase()
}
