//! Champion records: positions, what the game's profile gives and what stands in for a champion a
//! source does not list.

mod common;

use gamedata::{DamageType, OrderedMap};
use gamedata_builder::assemble::champion;
use gamedata_builder::js::stringify;
use gamedata_builder::model::{GameChampion, MerakiChampion};
use serde_json::{json, Value};

use common::*;

fn meraki(positions: &[&str], adaptive: &str) -> MerakiChampion {
    serde_json::from_value(json!({ "resource": "MANA", "roles": ["BURST"], "adaptiveType": adaptive,
        "positions": positions }))
    .unwrap()
}

fn game(edit: impl FnOnce(&mut Value)) -> GameChampion {
    let mut file = game_champion();
    edit(&mut file);
    serde_json::from_value(file).unwrap()
}

fn ratings(built: &gamedata::Champion) -> String {
    stringify(&built.ratings).unwrap()
}

#[test]
fn positions_are_ordered_by_pick_rate() {
    let rates: OrderedMap<f64> = [("TOP", 0.004), ("JUNGLE", 2.675), ("MIDDLE", 7.0), ("BOTTOM", 0.0), ("SUPPORT", 7.0)]
        .map(|(position, rate)| (position.to_string(), rate))
        .into_iter()
        .collect();
    let known = meraki(&["BOTTOM", "TOP"], "PHYSICAL_DAMAGE");
    let built = champion(&parsed_champion(common::champion()), Some(&known), None, Some(&rates)).unwrap();
    // Equal rates keep their order; a rate that rounds to 0 does not add its position.
    assert_eq!(built.positions, ["MIDDLE", "SUPPORT", "JUNGLE", "BOTTOM", "TOP"]);
    let shares = stringify(&built.position_rates).unwrap();
    assert_eq!(shares, r#"{"TOP":0,"JUNGLE":2.68,"MIDDLE":7,"BOTTOM":0,"SUPPORT":7}"#);
}

#[test]
fn the_games_scores_are_the_ratings_and_zero_is_one_of_them() {
    let built = champion(&parsed_champion(common::champion()), None, Some(&game(|_| {})), None).unwrap();
    assert_eq!(ratings(&built), r#"{"damage":3,"toughness":1,"control":2,"mobility":3,"utility":1,"difficulty":2}"#);
    let zeros = game(|file| {
        file["playstyleInfo"] = json!({ "damage": 0, "durability": 0, "crowdControl": 0, "mobility": 0, "utility": 0 });
        file["tacticalInfo"]["difficulty"] = json!(0);
    });
    let built = champion(&parsed_champion(common::champion()), None, Some(&zeros), None).unwrap();
    assert_eq!(ratings(&built), r#"{"damage":0,"toughness":0,"control":0,"mobility":0,"utility":0,"difficulty":0}"#);
}

#[test]
fn the_damage_type_is_the_games_and_a_mixed_one_follows_the_adaptive_force() {
    let en = parsed_champion(common::champion());
    let cases = [
        ("kMagic", "PHYSICAL_DAMAGE", DamageType::Ap),
        ("kPhysical", "MAGIC_DAMAGE", DamageType::Ad),
        ("kMixed", "PHYSICAL_DAMAGE", DamageType::Ad),
        ("kMixed", "MAGIC_DAMAGE", DamageType::Ap),
        ("kSomethingNew", "PHYSICAL_DAMAGE", DamageType::Ad),
        // No adaptive force to follow: Data Dragon's scores (magic 8, attack 3).
        ("kMixed", "", DamageType::Ap),
    ];
    for (kind, adaptive, expected) in cases {
        let file = game(|file| file["tacticalInfo"]["damageType"] = json!(kind));
        let built = champion(&en, Some(&meraki(&[], adaptive)), Some(&file), None).unwrap();
        assert_eq!(built.damage_type, expected, "{kind} {adaptive}");
    }
}

#[test]
fn the_attack_type_is_the_games_not_the_range() {
    let melee = game(|file| file["tacticalInfo"]["attackType"] = json!("melee"));
    let mut en = common::champion();
    // Ranged by its range, melee by the game.
    let built = champion(&parsed_champion(en.clone()), None, Some(&melee), None).unwrap();
    assert_eq!(built.attack_type, "MELEE");
    en["stats"]["attackrange"] = json!(125);
    let built = champion(&parsed_champion(en), None, Some(&game(|_| {})), None).unwrap();
    assert_eq!(built.attack_type, "RANGED");
}

#[test]
fn a_champion_no_source_lists_gets_the_stand_ins() {
    let built = champion(&parsed_champion(common::champion()), None, None, None).unwrap();
    assert_eq!((built.resource.as_str(), built.attack_type.as_str()), ("MANA", "RANGED"));
    assert_eq!(built.positions, ["MIDDLE"]);
    assert_eq!(built.archetypes, ["MAGE", "ASSASSIN"]);
    assert_eq!(built.damage_type, DamageType::Ap);
    assert_eq!(ratings(&built), r#"{"damage":3,"toughness":2,"control":2,"mobility":2,"utility":2,"difficulty":2}"#);
    assert_eq!(built.scaling, None);
    let text = stringify(&built).unwrap();
    assert!(text.contains(r#""positionRates":null,"#) && !text.contains("scaling"), "{text}");
    // The order of the TypeScript object.
    assert!(text.starts_with(r#"{"id":"Ahri","key":103,"tags":["Mage","Assassin"],"resource":"MANA","info":{"attack":3,"#));
}
