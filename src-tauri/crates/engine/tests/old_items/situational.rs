//! What the enemy threats make an item worth: which rules fire and in what order.

use engine::old_items::situational;
use engine::{Defence, ItemStyle, ParamValue, Threats};
use gamedata::Item;

use crate::common::db;

// An item holding only what the rules read.
fn item(stats: &[(&str, f64)], flags: &[&str]) -> Item {
    let mut item = db().items()[0].clone();
    item.features.stats = stats.iter().map(|(stat, v)| (stat.to_string(), *v)).collect();
    item.features.flags = flags.iter().map(|flag| (flag.to_string(), true)).collect();
    item.features.passives = Vec::new();
    item.features.values = None;
    item
}

fn all() -> Item {
    item(&[("armorPen", 30.0), ("armor", 40.0)], &["grievous", "maxHpDamage", "stasis", "spellshield"])
}

fn angry() -> Threats {
    let defence = Some(Defence { armor: 150.0, mr: 50.0, hp: 3000.0 });
    Threats { ad: 0.8, ap: 0.6, healing: 0.6, burst_ad: 0.3, defence, ..Threats::default() }
}

#[test]
fn reasons_come_in_the_order_of_the_rules_with_the_enemy_number_that_explains_them() {
    let reasons = situational(&all(), ItemStyle::Marksman, &angry());
    let keys: Vec<&str> = reasons.iter().map(|r| r.key).collect();
    assert_eq!(keys, [
        "build.grievous", "build.penVsArmor", "build.vsHealth", "build.armor", "build.stasis", "build.spellshield",
    ]);
    let params = reasons[1].params.as_ref().unwrap();
    assert_eq!(params.len(), 1);
    assert_eq!(params.get("armor"), Some(&ParamValue::from(150.0)));
    assert!(reasons[0].params.is_none());
}

#[test]
fn a_reason_worth_nothing_is_left_out() {
    // Armour just over the floor is not a reason to buy penetration yet.
    let defence = Some(Defence { armor: 91.0, mr: 30.0, hp: 2000.0 });
    let calm = Threats { defence, ..Threats::default() };
    assert!(situational(&all(), ItemStyle::Marksman, &calm).is_empty());
}

#[test]
fn a_style_that_deals_no_damage_gets_no_penetration_reason() {
    for t in [angry(), Threats { tanks: 1.0, ..Threats::default() }] {
        let reasons = situational(&all(), ItemStyle::Enchanter, &t);
        let penetration = ["build.penVsArmor", "build.vsHealth", "build.penVsTanks"];
        assert!(reasons.iter().all(|r| !penetration.contains(&r.key)));
    }
}
