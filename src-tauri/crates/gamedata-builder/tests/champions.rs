//! Champion records: positions, ratings and what stands in for a champion Meraki does not list.

mod common;

use gamedata::DamageType;
use gamedata_builder::assemble::champion;
use gamedata_builder::js::stringify;
use gamedata_builder::model::{MerakiChampion, Rate};
use serde_json::json;

use common::*;

fn meraki(positions: &[&str], ratings: serde_json::Value) -> MerakiChampion {
    serde_json::from_value(json!({ "resource": "MANA", "roles": ["BURST"], "attackType": "RANGED",
        "adaptiveType": "PHYSICAL_DAMAGE", "positions": positions, "attributeRatings": ratings }))
    .unwrap()
}

#[test]
fn positions_are_ordered_by_play_rate() {
    // Read from text, as the builder does: the order of the keys is part of the input.
    let rates: gamedata::OrderedMap<Rate> = serde_json::from_str(
        r#"{"TOP":{"playRate":0.004},"JUNGLE":{"playRate":2.675},"MIDDLE":{"playRate":7},"BOTTOM":{"playRate":null},"UTILITY":{"playRate":7}}"#,
    )
    .unwrap();
    let known = meraki(&["BOTTOM", "TOP"], json!({}));
    let built = champion(&parsed_champion(common::champion()), Some(&known), Some(&rates)).unwrap();
    // Equal rates keep their order; a rate that rounds to 0 does not add its position.
    assert_eq!(built.positions, ["MIDDLE", "SUPPORT", "JUNGLE", "BOTTOM", "TOP"]);
    let shares = stringify(&built.position_rates).unwrap();
    assert_eq!(shares, r#"{"TOP":0,"JUNGLE":2.68,"MIDDLE":7,"BOTTOM":0,"SUPPORT":7}"#);
}

#[test]
fn a_rating_of_zero_counts_as_missing() {
    let known = meraki(&["MIDDLE"], json!({ "damage": 0, "toughness": null, "control": 1, "mobility": 0 }));
    let built = champion(&parsed_champion(common::champion()), Some(&known), None).unwrap();
    let ratings = stringify(&built.ratings).unwrap();
    assert_eq!(ratings, r#"{"damage":3,"toughness":2,"control":1,"mobility":2,"utility":2,"difficulty":2}"#);
    assert_eq!(built.damage_type, DamageType::Ad);
    assert_eq!(built.position_rates, None);
}

#[test]
fn a_champion_meraki_does_not_list_gets_the_stand_ins() {
    let built = champion(&parsed_champion(common::champion()), None, None).unwrap();
    assert_eq!((built.resource.as_str(), built.attack_type.as_str()), ("MANA", "RANGED"));
    assert_eq!(built.positions, ["MIDDLE"]);
    assert_eq!(built.archetypes, ["MAGE", "ASSASSIN"]);
    assert_eq!(built.damage_type, DamageType::Ap);
    assert_eq!(built.scaling, None);
    let text = stringify(&built).unwrap();
    assert!(text.contains(r#""positionRates":null,"#) && !text.contains("scaling"), "{text}");
    // The order of the TypeScript object.
    assert!(text.starts_with(r#"{"id":"Ahri","key":103,"tags":["Mage","Assassin"],"resource":"MANA","info":{"attack":3,"#));
}
