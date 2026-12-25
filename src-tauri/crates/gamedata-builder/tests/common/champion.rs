//! Ahri as the client's champion file and the game's record describe her.

use gamedata_builder::model::{champion_record, ClientChampion, SourceChampion};
use serde_json::{json, Value};

/// The client's file, in any language.
pub fn champion() -> Value {
    let spell = |key: &str| {
        json!({ "name": key, "description": "Deals damage.", "dynamicDescription": "Deals @Damage@ damage.",
            "cost": "@Cost@ Mana", "cooldownCoefficients": [7, 7, 7, 7, 7, 7, 7],
            "costCoefficients": [60, 60, 60, 60, 60, 60, 60], "range": [900, 900, 900, 900, 900, 900, 900],
            "abilityIconPath": format!("/lol-game-data/assets/ASSETS/Characters/Ahri/HUD/Icons2D/Ahri{key}.png") })
    };
    json!({ "id": 103, "name": "Ahri", "title": "the Nine-Tailed Fox", "shortBio": "A fox.",
        "roles": ["mage", "assassin"],
        "tacticalInfo": { "style": 10, "difficulty": 2, "damageType": "kMagic", "attackType": "ranged" },
        "playstyleInfo": { "damage": 3, "durability": 1, "crowdControl": 2, "mobility": 3, "utility": 1 },
        "passive": { "name": "Essence Theft", "description": "Heals.",
            "abilityIconPath": "/lol-game-data/assets/ASSETS/Characters/Ahri/HUD/Icons2D/Ahri_SoulEater2.png" },
        "spells": (["Q", "W", "E", "R"].map(spell)) })
}

/// The game's record of a champion with this alias.
pub fn record_file(alias: &str) -> Value {
    let modifiable = |value: f64| json!({ "baseValue": value });
    let mut root = json!({ "__type": "CharacterRecord", "baseMR": 30, "mrPerLevel": 1.3,
        "characterToolData": { "attackRank": 3, "defenseRank": 4, "magicRank": 8, "difficultyRank": 5 },
        "primaryAbilityResource": { "arBaseModifiable": modifiable(418.0), "arPerLevelModifiable": modifiable(25.0),
            "arBaseStaticRegenModifiable": modifiable(1.6), "arRegenPerLevelModifiable": modifiable(0.16) },
        "spells": (["Q", "W", "E", "R"].map(|key| format!("Characters/{alias}/Spells/{alias}{key}"))),
        "passive1IconName": "ASSETS/Characters/Ahri/HUD/Icons2D/ahri_souleater2.dds",
        "mCharacterPassiveSpell": format!("Characters/{alias}/Spells/{alias}P") });
    let stats = [
        ("baseHPModifiable", 590.0),
        ("hpPerLevelModifiable", 104.0),
        ("baseMoveSpeedModifiable", 330.0),
        ("baseArmorModifiable", 21.0),
        ("armorPerLevelModifiable", 4.7),
        ("attackRangeModifiable", 550.0),
        ("baseStaticHPRegenModifiable", 0.5),
        ("hpRegenPerLevelModifiable", 0.12),
        ("baseDamageModifiable", 53.0),
        ("damagePerLevelModifiable", 3.0),
        ("attackSpeedPerLevelModifiable", 2.0),
        ("attackSpeedModifiable", 0.668),
    ];
    for (name, value) in stats {
        root[name] = modifiable(value);
    }
    let mut file = json!({ format!("Characters/{alias}/CharacterRecords/Root"): root });
    for (key, levels) in [("Q", 5), ("W", 5), ("E", 5), ("R", 3)] {
        let level_up = json!({ "levelCount": levels, "Elements": [{ "type": "Cost" }] });
        let spell = json!({ "__type": "SpellObject",
            "mSpell": { "mClientData": { "mTooltipData": { "mLists": { "LevelUp": level_up } } } } });
        file[format!("Characters/{alias}/Spells/{alias}{key}")] = spell;
    }
    // What the combat sheet needs beside the four: the passive.
    file[format!("Characters/{alias}/Spells/{alias}P")] = json!({ "__type": "SpellObject", "mSpell": {} });
    file
}

pub fn parsed_champion(value: Value) -> ClientChampion {
    serde_json::from_value(value).unwrap()
}

/// Ahri's record as read, with what `edit` changes in its file.
pub fn source_champion(edit: impl FnOnce(&mut Value)) -> SourceChampion {
    let mut file = record_file("Ahri");
    edit(&mut file);
    let bin = file.to_string().into_bytes();
    let record = champion_record(&bin, "Ahri").unwrap();
    SourceChampion { id: "Ahri".into(), key: 103, record, bin }
}
