//! What a champion's abilities scale with, read from the fork's ability data.

use gamedata_builder::model::MerakiChampion;
use gamedata_builder::text::champion_scaling;
use serde_json::{json, Value};

fn row(attribute: &str, modifiers: &[([f64; 2], &str)]) -> Value {
    let modifiers: Vec<Value> = modifiers.iter().map(|(values, unit)| json!({ "values": values, "units": [unit, unit] })).collect();
    json!({ "attribute": attribute, "modifiers": modifiers })
}

fn ability(description: &str, leveling: &[Value]) -> Value {
    json!([{ "effects": [{ "description": description, "leveling": leveling }] }])
}

fn champion(abilities: Value) -> MerakiChampion {
    let mut value = json!({ "resource": "MANA", "roles": [], "attackType": "MELEE", "positions": [] });
    value["abilities"] = abilities;
    serde_json::from_value(value).unwrap()
}

#[test]
fn damage_ratios_are_taken_at_maximum_rank_once_per_ability_and_capped() {
    let kit = champion(json!({
        "P": ability("Basic attacks on-hit deal bonus magic damage.", &[row("Bonus Magic Damage", &[([10.0, 20.0], ""), ([30.0, 30.0], "% AP")])]),
        "Q": ability("Fires missiles.", &[
            row("Damage Per Missile", &[([40.0, 100.0], ""), ([55.0, 55.0], "% bonus AD"), ([20.0, 20.0], "% AP")]),
            row("Total Damage", &[([90.0, 225.0], ""), ([124.0, 124.0], "% bonus AD"), ([45.0, 45.0], "% AP")]),
        ]),
        "W": ability("Heals herself.", &[row("Heal", &[([50.0, 90.0], ""), ([80.0, 80.0], "% AP")])]),
        "E": ability("Gains bonus attack speed.", &[]),
        "R": ability("A storm of blades.", &[row("Total Physical Damage", &[([300.0, 900.0], ""), ([600.0, 900.0], "% AD")])]),
    }));
    let scaling = champion_scaling(Some(&kit)).unwrap();
    // P 30 + Q 45 (the heal's ratio does not count); Q 124 + R capped at 150.
    assert_eq!((scaling.ap, scaling.ad), (75.0, 274.0));
    assert_eq!((scaling.attack, scaling.on_hit, scaling.attack_speed, scaling.crit, scaling.crit_chance), (2, 1, 1, 0, 0));
}

#[test]
fn critical_strikes_in_the_kit_are_counted_crit_chance_scaling_apart() {
    let kit = champion(
        json!({ "P": ability("His critical strike chance is doubled.", &[]), "Q": ability("Can critically strike.", &[]), "W": [], "E": [], "R": [] }),
    );
    let scaling = champion_scaling(Some(&kit)).unwrap();
    assert_eq!((scaling.crit, scaling.crit_chance), (2, 1));
    assert_eq!(champion_scaling(None), None);
    let without = serde_json::from_value(json!({ "resource": "MANA", "roles": [], "attackType": "MELEE", "positions": [] })).unwrap();
    assert_eq!(champion_scaling(Some(&without)), None);
}
