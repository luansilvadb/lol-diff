//! What each source gives a champion's record, and what stands in for one that lacks it.

mod common;

use gamedata_builder::database::build_database;
use serde_json::json;

use common::*;

#[test]
fn each_field_comes_from_its_source() {
    let (champions, warnings) = built(&complete(), "game-fields").unwrap();
    assert_eq!(warnings, [] as [&str; 0]);
    let ahri = &champions[0];
    // The client's file: damage and attack type and the ratings.
    assert_eq!((&ahri["damageType"], &ahri["attackType"]), (&json!("AP"), &json!("RANGED")));
    let ratings = json!({ "damage": 3, "toughness": 1, "control": 2, "mobility": 3, "utility": 1, "difficulty": 2 });
    assert_eq!(ahri["ratings"], ratings);
    // The game's record: stats and the shop's scores.
    assert_eq!((&ahri["stats"]["hp"], &ahri["info"]["magic"]), (&json!(590), &json!(8)));
    // The statistics: percentages of two decimals, in the database's order.
    assert_eq!(ahri["positions"], json!(["MIDDLE", "BOTTOM"]));
    // Read from the file itself: a parsed value would not keep the order.
    let out = folder("game-order");
    build_database(&complete(), &options(&out, false), &|_| {}).unwrap();
    let written = std::fs::read_to_string(out.join("champions.json")).unwrap();
    let rates = r#""positionRates":{"TOP":0,"JUNGLE":0,"MIDDLE":5.42,"BOTTOM":1,"SUPPORT":0}"#;
    assert!(written.contains(rates), "{written}");
}

#[test]
fn a_champion_one_source_lacks_gets_its_stand_ins_and_a_warning() {
    let mut no_rate = complete();
    no_rate.0.insert(statistics_url("15.9"), statistics(&no_rates()));
    let (champions, warnings) = built(&no_rate, "game-no-rate").unwrap();
    assert_eq!(warnings, ["CommunityDragon champion statistics list no position for Ahri (103)"]);
    assert_eq!((&champions[0]["positionRates"], &champions[0]["positions"]), (&json!(null), &json!(["MIDDLE"])));
}

#[test]
fn a_damage_type_nobody_knows_is_said() {
    let mut source = complete();
    let mut file = champion();
    file["tacticalInfo"]["damageType"] = json!("kTrue");
    source.0.insert(champion_file_url("15.9", "103"), file.to_string());
    let (champions, warnings) = built(&source, "game-unknown-type").unwrap();
    assert_eq!(champions[0]["damageType"], "AP", "the one Ahri is built for");
    assert_eq!(warnings, ["CommunityDragon champions: Ahri has the damage type \"kTrue\", which is not known"]);
}
