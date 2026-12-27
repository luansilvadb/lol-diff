use std::path::PathBuf;

use gamedata::kit::{Factor, Kit, Slot, Stat};
use gamedata_kits::{read_champion, Strings};
use serde_json::Value;

fn fixture(path: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(path);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

pub(super) fn kit(champion: &str) -> Kit {
    let strings = Strings::from_table(&fixture("critical/lol.stringtable.json"));
    let file = fixture(&format!("critical/characters/{champion}.bin.json"));
    read_champion(champion, &file, &strings).unwrap_or_else(|error| panic!("{champion}: {error}"))
}

fn q(sheet: &Kit) -> &gamedata::kit::Ability {
    ability(sheet, Slot::Q)
}

pub(super) fn ability(sheet: &Kit, slot: Slot) -> &gamedata::kit::Ability {
    sheet.abilities.iter().find(|ability| ability.slot == slot && ability.form.is_none()).expect("ability")
}

fn term_has_stat(hit: &gamedata::kit::Hit, stat: Stat) -> bool {
    hit.formula.terms.iter().any(|term| {
        term.factors.iter().any(|factor| matches!(factor, Factor::Stat(found) if found.stat == stat))
    })
}

fn term_has_stacks(hit: &gamedata::kit::Hit) -> bool {
    hit.formula.terms.iter().any(|term| term.factors.iter().any(|factor| matches!(factor, Factor::Stacks(_))))
}

fn value(hit: &gamedata::kit::Hit, ad: f64, bonus_ad: f64, stacks: f64, crit_chance: f64) -> f64 {
    hit.formula.value(5, 18, &|factor| match factor {
        Factor::Stat(found) if found.stat == Stat::AttackDamage => {
            if found.scope == gamedata::kit::Scope::Bonus { bonus_ad } else { ad }
        }
        Factor::Stat(found) if found.stat == Stat::CritChance => crit_chance,
        Factor::Stat(found) if found.stat == Stat::CritDamage => 2.0,
        Factor::Stacks(_) => stacks,
        _ => 0.0,
    })
}

#[test]
fn nasus_q_crits_its_flat_damage_and_attack_but_not_stacks() {
    let sheet = kit("nasus");
    let hits: Vec<_> = q(&sheet).hits.iter().filter(|hit| hit.source == "TotalDamage").collect();
    assert_eq!(hits.len(), 2, "Q is split into critical and stack damage: {}; all hits: {:?}", hits.len(), q(&sheet).hits);
    let crit = hits.iter().find(|hit| hit.crit).expect("critical part");
    let stacks = hits.iter().find(|hit| !hit.crit).expect("uncritical stack part");
    assert!(term_has_stat(crit, Stat::AttackDamage));
    assert!(!term_has_stacks(crit));
    assert!(term_has_stacks(stacks));
    assert!(!term_has_stat(stacks, Stat::AttackDamage));
    assert_eq!(2.0 * value(crit, 200.0, 0.0, 300.0, 0.0) + value(stacks, 200.0, 0.0, 300.0, 0.0), 920.0);
}

#[test]
fn yasuo_q_crits_only_its_attack_damage_ratio() {
    let sheet = kit("yasuo");
    let hits: Vec<_> = q(&sheet).hits.iter().filter(|hit| hit.source == "TotalDamage").collect();
    assert_eq!(hits.len(), 2, "Q is split into fixed and AD damage: {}; all hits: {:?}", hits.len(), q(&sheet).hits);
    let crit = hits.iter().find(|hit| hit.crit).expect("critical AD ratio");
    let fixed = hits.iter().find(|hit| !hit.crit).expect("fixed damage");
    assert!(term_has_stat(crit, Stat::AttackDamage));
    assert!(!term_has_stat(fixed, Stat::AttackDamage));
    assert_eq!(value(crit, 200.0, 0.0, 0.0, 0.0) * 1.9 + value(fixed, 200.0, 0.0, 0.0, 0.0), 500.0);
    assert_eq!(hits.iter().filter(|hit| hit.on_hit).count(), 1);
}

#[test]
fn yone_q_crits_only_its_attack_damage_ratio() {
    let sheet = kit("yone");
    let hits: Vec<_> = q(&sheet).hits.iter().filter(|hit| hit.source == "QDamage").collect();
    assert_eq!(hits.len(), 2, "Q is split into fixed and AD damage: {hits:?}");
    let crit = hits.iter().find(|hit| hit.crit).expect("critical AD ratio");
    let fixed = hits.iter().find(|hit| !hit.crit).expect("fixed damage");
    assert!(term_has_stat(crit, Stat::AttackDamage));
    assert!(!term_has_stat(fixed, Stat::AttackDamage));
    assert_eq!(value(crit, 200.0, 0.0, 0.0, 0.0) * 1.9 + value(fixed, 200.0, 0.0, 0.0, 0.0), 524.0);
    assert_eq!(hits.iter().filter(|hit| hit.on_hit).count(), 1);
}

#[test]
fn garen_q_keeps_its_bonus_damage_out_of_critical_strikes() {
    let sheet = kit("garen");
    let hit = q(&sheet).hits.iter().find(|hit| hit.source == "TotalDamage").expect("Q damage");
    assert!(!hit.crit);
    assert!(!hit.replaces_attack);
    assert_eq!(value(hit, 200.0, 0.0, 0.0, 1.0), 250.0);
    assert_eq!(2.0 * 200.0 + value(hit, 200.0, 0.0, 0.0, 1.0), 650.0);
}

#[test]
fn trundle_q_keeps_its_bonus_damage_out_of_critical_strikes() {
    let sheet = kit("trundle");
    let hit = q(&sheet).hits.iter().find(|hit| hit.source == "TotalDamage").expect("Q damage");
    assert!(!hit.crit);
    assert!(!hit.replaces_attack);
    assert_eq!(value(hit, 200.0, 0.0, 0.0, 1.0), 200.0);
    assert_eq!(2.0 * 200.0 + value(hit, 200.0, 0.0, 0.0, 1.0), 600.0);
}

#[test]
fn volibear_q_keeps_its_bonus_damage_out_of_critical_strikes() {
    let sheet = kit("volibear");
    let hit = q(&sheet).hits.iter().find(|hit| hit.source == "CalculatedDamage").expect("Q damage");
    assert!(!hit.crit);
    assert!(!hit.replaces_attack);
    assert_eq!(value(hit, 200.0, 100.0, 0.0, 1.0), 210.0);
    assert_eq!(2.0 * 200.0 + value(hit, 200.0, 100.0, 0.0, 1.0), 610.0);
}

#[test]
fn renekton_w_leaves_its_critical_strike_to_the_attack_alone() {
    let sheet = kit("renekton");
    let hit = ability(&sheet, Slot::W)
        .hits
        .iter()
        .find(|hit| hit.source == "BasicTotalDamage")
        .expect("W damage");
    assert!(!hit.crit);
    assert!(!hit.replaces_attack);
    // At rank 5, 130 + 150% AD of 200 is 430; the attack is 200 of it and the rest, 230, never crits.
    // The attack's own strike is the whole of the critical: items are not counted a second time.
    assert_eq!(value(hit, 200.0, 0.0, 0.0, 1.0), 230.0);
    assert_eq!(2.0 * 200.0 + value(hit, 200.0, 0.0, 0.0, 1.0), 630.0);
    let fury = ability(&sheet, Slot::W).hits.iter().find(|hit| hit.source == "EmpTotalDamage").expect("empowered W damage");
    assert!(!fury.crit);
    assert!(!fury.replaces_attack);
    // With fury, 195 + 225% AD of 200 is 645, less the attack's 200.
    assert_eq!(value(fury, 200.0, 0.0, 0.0, 1.0), 445.0);
}

fn contains_key(value: &Value, key: &str) -> bool {
    match value {
        Value::Object(object) => object.contains_key(key) || object.values().any(|item| contains_key(item, key)),
        Value::Array(items) => items.iter().any(|item| contains_key(item, key)),
        _ => false,
    }
}

fn contains_crit_stat(value: &Value) -> bool {
    match value {
        Value::Object(object) => {
            object.get("stat").and_then(Value::as_str).is_some_and(|name| name == "CritChance" || name == "CritDamage")
                || object.values().any(contains_crit_stat)
        }
        Value::Array(items) => items.iter().any(contains_crit_stat),
        _ => false,
    }
}

fn has_crit_stack(value: &Value) -> bool {
    match value {
        Value::Object(object) => {
            let bad_hit = object.get("crit").and_then(Value::as_bool) == Some(true)
                && object.get("formula").is_some_and(|formula| {
                    contains_key(formula, "Stacks") && !contains_crit_stat(formula)
                });
            bad_hit || object.values().any(has_crit_stack)
        }
        Value::Array(items) => items.iter().any(has_crit_stack),
        _ => false,
    }
}

#[test]
fn flags_any_global_critical_multiplier_on_a_stack() {
    let broken = serde_json::json!({
        "hits": [{ "crit": true, "formula": { "t": [{ "c": [1.0], "x": [{ "Stacks": "sample" }] }] } }]
    });
    assert!(has_crit_stack(&broken), "the general check must catch a crit-marked stack hit");
    for champion in [
        "nasus", "smolder", "senna", "tryndamere", "gangplank", "yasuo", "yone", "viego", "jhin", "kindred",
        "garen", "trundle", "volibear", "renekton",
    ] {
        let sheet = serde_json::to_value(kit(champion)).expect("sheet serialization");
        assert!(!has_crit_stack(&sheet), "{champion} has a critical multiplier on stacks");
    }
}
