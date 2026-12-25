//! The game's record of one of the fake world's champions.

use serde_json::{json, Value};

/// `stats` are the champion's own: `hp`, `attackrange` and any other field of the record by name.
pub(super) fn record_file(alias: &str, stats: &Value) -> Value {
    let modifiable = |value: &Value| json!({ "baseValue": value });
    let mut root = json!({ "__type": "CharacterRecord", "baseMR": 30, "mrPerLevel": 1.3,
        "characterToolData": { "attackRank": 3, "defenseRank": 4, "magicRank": 8, "difficultyRank": 5 },
        "primaryAbilityResource": { "arBaseModifiable": modifiable(&json!(418)),
            "arPerLevelModifiable": modifiable(&json!(25)), "arBaseStaticRegenModifiable": modifiable(&json!(1.6)),
            "arRegenPerLevelModifiable": modifiable(&json!(0.16)) },
        "spells": (["Q", "W", "E", "R"].map(|key| format!("Characters/{alias}/Spells/{alias}{key}"))),
        "passive1IconName": format!("ASSETS/passive/{alias}P.dds"),
        "mCharacterPassiveSpell": format!("Characters/{alias}/Spells/{alias}P") });
    let fixed = [
        ("hpPerLevelModifiable", 104.0),
        ("baseMoveSpeedModifiable", 330.0),
        ("baseArmorModifiable", 21.0),
        ("armorPerLevelModifiable", 4.7),
        ("baseStaticHPRegenModifiable", 0.5),
        ("hpRegenPerLevelModifiable", 0.12),
        ("baseDamageModifiable", 53.0),
        ("damagePerLevelModifiable", 3.0),
        ("attackSpeedPerLevelModifiable", 2.0),
        ("attackSpeedModifiable", 0.668),
    ];
    for (name, value) in fixed {
        root[name] = modifiable(&json!(value));
    }
    root["baseHPModifiable"] = modifiable(&stats["hp"]);
    root["attackRangeModifiable"] = modifiable(&stats["attackrange"]);
    for (name, value) in stats.as_object().into_iter().flatten() {
        if name != "hp" && name != "attackrange" {
            root[name.as_str()] = modifiable(value);
        }
    }
    let mut file = json!({ format!("Characters/{alias}/CharacterRecords/Root"): root });
    for key in ["Q", "W", "E", "R"] {
        let level_up = json!({ "levelCount": 5, "Elements": [{ "type": "Cost" }] });
        let spell = json!({ "__type": "SpellObject",
            "mSpell": { "mClientData": { "mTooltipData": { "mLists": { "LevelUp": level_up } } } } });
        file[format!("Characters/{alias}/Spells/{alias}{key}")] = spell;
    }
    // What the combat sheet needs beside the four: the passive.
    file[format!("Characters/{alias}/Spells/{alias}P")] = json!({ "__type": "SpellObject", "mSpell": {} });
    file
}
