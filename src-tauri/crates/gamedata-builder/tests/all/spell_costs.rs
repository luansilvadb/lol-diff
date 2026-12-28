//! A cost the client's file leaves at 0 is told as the listed record of the spell has it.

use std::fs;

use gamedata::DbTexts;
use gamedata_builder::database::build_database;
use serde_json::{json, Value};

use crate::common::*;

// Ahri's E with no figure in the client's file and `spends` in its record, as each language tells it.
fn told(name: &str, spends: &Value) -> [String; 2] {
    let mut network = network();
    let mut record = record_file("Ahri");
    for (field, ranks) in spends.as_object().unwrap() {
        record["Characters/Ahri/Spells/AhriE"]["mSpell"][field] = ranks.clone();
    }
    network.0.insert(record_url("15.9", "ahri"), record.to_string());
    let mut file = champion();
    file["spells"][2]["costCoefficients"] = json!([0, 0, 0, 0, 0, 0, 0]);
    let lines = [("default", "en_us", "@Cost@ @AbilityResourceName@"), ("pt_br", "pt_br", "@Cost@ de @AbilityResourceName@")];
    for (locale, game, line) in lines {
        file["spells"][2]["cost"] = json!(line);
        network.0.insert(client_url("15.9", locale, "champions/103.json"), file.to_string());
        let entries = json!({ tooltip_key(1001): composed("", ""), "spell_summonerflash_name": "Flash",
            "spell_listtype_cost": "Cost", "game_ability_resource_mp": "Mana" });
        network.0.insert(strings_url("15.9", game), json!({ "entries": entries }).to_string());
    }
    let out = folder(name);
    build_database(&network, &options(&out, false), &|_| {}).unwrap();
    ["pt-BR", "en"].map(|lang| {
        let read = fs::read(out.join(format!("texts/{lang}.json"))).unwrap();
        serde_json::from_slice::<DbTexts>(&read).unwrap().champions["Ahri"].spells[2].cost_type.clone()
    })
}

#[test]
fn a_cost_only_the_record_has_is_told_from_it() {
    let shown = json!({ "manaUiOverride": [50, 50, 50, 50, 50, 50] });
    assert_eq!(told("cost_shown", &shown), ["50 de Mana", "50 Mana"]);
    let spent = json!({ "mana": [40, 45, 50, 55, 60, 65] });
    assert_eq!(told("cost_spent", &spent), ["40/45/50/55/60 de Mana", "40/45/50/55/60 Mana"]);
    // The figure the interface is given stands over the one the spell spends.
    let both = json!({ "manaUiOverride": [50, 50, 50, 50, 50, 50], "mana": [10, 10, 10, 10, 10, 10] });
    assert_eq!(told("cost_both", &both), ["50 de Mana", "50 Mana"]);
    assert_eq!(told("cost_nowhere", &json!({})), ["", ""]);
}
