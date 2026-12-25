//! What the game's side of the fake world says: a record for every champion, its profile in the
//! champion files, pick rates that list nobody and item records without effects until
//! `add_optional_data`. The addresses are written out: they are part of what the tests check.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

use super::{champion_base, record_file, World, HOST};

const CLIENT: &str = "plugins/rcp-be-lol-game-data/global";
const STATISTICS: &str = "plugins/rcp-fe-lol-champion-statistics/global/default";

#[derive(Clone)]
pub struct Game {
    /// Position -> champion key -> fraction of the position's picks.
    pub rates: Value,
    /// Parts of champion files other than the usual ones, by champion key.
    pub changed: BTreeMap<String, Value>,
    /// Champion keys without a file.
    pub missing: BTreeSet<String>,
    /// Whether the item records and tooltips carry an effect.
    pub effects: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self { rates: no_rates(), changed: BTreeMap::new(), missing: BTreeSet::new(), effects: false }
    }
}

pub fn no_rates() -> Value {
    json!({ "TOP": {}, "JUNGLE": {}, "MIDDLE": {}, "BOTTOM": {}, "SUPPORT": {} })
}

/// The profile every champion file has, unless a test changes it.
pub fn champion_file() -> Value {
    json!({ "tacticalInfo": { "damageType": "kMagic", "attackType": "ranged", "difficulty": 2 },
        "playstyleInfo": { "damage": 3, "durability": 2, "crowdControl": 2, "mobility": 2, "utility": 2 } })
}

pub fn latest_url() -> String {
    format!("{HOST}/latest/content-metadata.json")
}

pub fn client_url(patch: &str, locale: &str, name: &str) -> String {
    format!("{HOST}/{patch}/{CLIENT}/{locale}/v1/{name}")
}

/// Every list that says what the patch holds.
pub fn watched(patch: &str) -> Vec<String> {
    let mut folders: Vec<String> = ["", "game/", "game/data/maps/shipping/map11/"].map(String::from).into();
    folders.push(format!("{STATISTICS}/"));
    for (game, client) in [("pt_br", "pt_br"), ("en_us", "default")] {
        folders.push(format!("game/{game}/data/menu/en_us/"));
        folders.push(format!("{CLIENT}/{client}/v1/"));
        folders.push(format!("{CLIENT}/{client}/v1/champions/"));
    }
    folders.iter().map(|folder| format!("{HOST}/json/{patch}/{folder}")).collect()
}

/// The list of the champion files.
pub fn listing_url(patch: &str) -> String {
    format!("{HOST}/json/{patch}/{CLIENT}/default/v1/champions/")
}

pub fn champions_folder(patch: &str) -> String {
    client_url(patch, "default", "champions/")
}

pub fn champion_file_url(patch: &str, key: &str) -> String {
    client_url(patch, "default", &format!("champions/{key}.json"))
}

pub fn records_url(patch: &str) -> String {
    format!("{HOST}/{patch}/game/items.cdtb.bin.json")
}

pub fn strings_url(patch: &str, locale: &str) -> String {
    format!("{HOST}/{patch}/game/{locale}/data/menu/en_us/lol.stringtable.json")
}

pub fn statistics_url(patch: &str) -> String {
    format!("{HOST}/{patch}/{STATISTICS}/rcp-fe-lol-champion-statistics.js")
}

impl World {
    // Every item of the world, with its record and its tooltip in both string tables.
    fn item_files(&self) -> Vec<(String, String)> {
        let passive = if self.game.effects { "<passive>Amp</passive><br>Deal @Amp@% increased damage." } else { "" };
        let tooltip = format!(
            "<mainText><section></section><section></section><section>{passive}</section><section></section><section></section></mainText>"
        );
        let mut records = Map::new();
        let mut strings = Map::new();
        for id in self.items.keys() {
            let key = format!("Item_{id}_Shop");
            records.insert(format!("Items/{id}"), json!({ "mDataValues": [{ "mName": "Amp", "mValue": 10 }],
                "sellBackModifier": 0.7, "mItemDataClient": { "mShopTooltip": key } }));
            strings.insert(key.to_lowercase(), json!(tooltip));
        }
        strings.insert("spell_summonerflash_name".into(), json!("Flash"));
        strings.insert("spell_listtype_cost".into(), json!("Cost"));
        let strings = json!({ "entries": strings, "revision": self.revision }).to_string();
        let mut files = vec![(records_url(self.patch()), Value::Object(records).to_string())];
        files.extend(["en_us", "pt_br"].map(|locale| (strings_url(self.patch(), locale), strings.clone())));
        files
    }

    // The champion files that exist and their records.
    fn champion_files(&self) -> Vec<(String, String)> {
        let patch = self.patch();
        let mut files = Vec::new();
        for (id, champion) in &self.champions {
            let key = champion["key"].as_str().unwrap();
            let record = format!("{HOST}/{patch}/game/data/characters/{0}/{0}.bin.json", id.to_lowercase());
            files.push((record, record_file(id, &champion["stats"]).to_string()));
            if self.game.missing.contains(key) {
                continue;
            }
            let mut file = champion_base(id);
            for part in [champion_file(), self.game.changed.get(key).cloned().unwrap_or_default()] {
                for (name, value) in part.as_object().into_iter().flatten() {
                    file[name] = value.clone();
                }
            }
            let file = file.to_string();
            files.push((client_url(patch, "pt_br", &format!("champions/{key}.json")), file.clone()));
            files.push((champion_file_url(patch, key), file));
        }
        files
    }

    /// What the patch holds but the client's lists of things: champion files and records, item
    /// files, the map and the statistics. `listings` tells them all.
    pub(super) fn game_files(&self) -> Vec<(String, String)> {
        let patch = self.patch();
        let content = json!({ "version": format!("{patch}.1234567+branch.releases.content.release") });
        let mut files = vec![(latest_url(), content.to_string())];
        files.extend(self.item_files());
        files.extend(self.champion_files());
        let sold: Vec<String> = self.items.keys().map(|id| format!("Items/{id}")).collect();
        let rift = json!({
            "Modes/CLASSIC": { "__type": "GameModeMapData", "mModeName": "CLASSIC", "itemLists": ["{list}"],
                "mGameplayConfig": "{config}" },
            "{list}": { "__type": "GameModeItemList", "mItems": sold },
            "{config}": { "__type": "GameplayConfig", "mSummonerSpells": ["Spells/SummonerFlash"] },
        });
        files.push((format!("{HOST}/{patch}/game/data/maps/shipping/map11/map11.bin.json"), rift.to_string()));
        let names = json!({ "Perks/E": { "mPerkId": 8112, "mPerkName": "E" },
            "Styles/Domination": { "mPerkStyleId": 8100, "mPerkStyleName": "Domination" } });
        files.push((format!("{HOST}/{patch}/game/perks.cdtb.bin.json"), names.to_string()));
        files.push((format!("{HOST}/{patch}/game/shared.cdtb.bin.json"), "{}".into()));
        files.push((statistics_url(patch), format!("x=JSON.parse('{}')", self.game.rates)));
        files
    }
}
