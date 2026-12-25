//! The client's other files and the game's records of a world with one item, one rune, one shard
//! and one summoner spell.

use gamedata_builder::model::ClientItem;
use serde_json::{json, Value};

/// Boots the shop sells, under this id.
pub fn item(id: u32) -> Value {
    json!({ "id": id, "name": "Boots",
        "description": "<mainText><stats><attention> 25</attention> Move Speed</stats></mainText>",
        "categories": ["Boots"], "price": 300, "priceTotal": 300, "from": [], "to": [3006], "inStore": true,
        "requiredChampion": "", "requiredAlly": "",
        "iconPath": "/lol-game-data/assets/ASSETS/Items/Icons2D/1001_Class_T1_BootsofSpeed.png" })
}

pub fn parsed_item(value: Value) -> ClientItem {
    serde_json::from_value(value).unwrap()
}

fn perk_icon(path: &str) -> String {
    format!("/lol-game-data/assets/v1/perk-images/{path}")
}

pub fn perks() -> Value {
    json!([
        { "id": 8112, "name": "Electrocute", "shortDesc": "Burst.",
          "iconPath": perk_icon("Styles/Domination/Electrocute/Electrocute.png") },
        { "id": 5008, "name": "Adaptive Force", "shortDesc": "+9",
          "iconPath": perk_icon("StatMods/StatModsAdaptiveForceIcon.png") },
    ])
}

pub fn styles() -> Value {
    json!({ "styles": [{ "id": 8100, "name": "Domination", "iconPath": perk_icon("Styles/7200_Domination.png"),
        "slots": [{ "type": "kKeyStone", "perks": [8112] }, { "type": "kStatMod", "perks": [5008] }] }] })
}

pub fn summoners() -> Value {
    json!([{ "id": 4, "name": "Flash", "description": "Blink.", "cooldown": 300, "gameModes": ["CLASSIC"],
        "iconPath": "/lol-game-data/assets/DATA/Spells/Icons2D/Summoner_flash.png" }])
}

/// The records of the rift: its classic mode sells these items and offers Flash.
pub fn rift(items: &[u32]) -> Value {
    let items: Vec<String> = items.iter().map(|id| format!("Items/{id}")).collect();
    json!({
        "Maps/Shipping/Map11/Modes/CLASSIC": { "__type": "GameModeMapData", "mModeName": "CLASSIC",
            "itemLists": ["{list}"], "mGameplayConfig": "{config}" },
        "{list}": { "__type": "GameModeItemList", "mItems": items },
        "{config}": { "__type": "GameplayConfig", "mSummonerSpells": ["Shared/Spells/SummonerFlash"] },
    })
}

pub fn perk_records() -> Value {
    json!({ "Perks/Electrocute": { "mPerkId": 8112, "mPerkName": "Electrocute" },
        "Perks/Styles/Domination": { "mPerkStyleId": 8100, "mPerkStyleName": "Domination" } })
}
