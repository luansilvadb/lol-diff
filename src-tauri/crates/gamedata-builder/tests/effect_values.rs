//! The numbers the engine scores items with and the flags the game's texts settle.

mod common;

use gamedata::OrderedMap;
use gamedata_builder::js::stringify;
use gamedata_builder::text::{effect_markup, effect_values, refine_flags, Markup};
use serde_json::{json, Value};

use common::*;

fn markup(body: &str, value: Value) -> Vec<Markup> {
    effect_markup(&composed(body, ""), &record(value), &table(json!({}))).0
}

#[track_caller]
fn values(body: &str, value: Value, expected: &str) {
    assert_eq!(stringify(&effect_values(&markup(body, value))).unwrap(), expected, "{body}");
}

fn hit(damage: &str) -> String {
    format!("Attacks deal <magicDamage>{damage}</magicDamage>.")
}

// A value of `flat` plus a share of a stat (0 ability power, 2 attack damage of the base).
fn scaling(flat: f64, stat: u64, ratio: f64) -> Value {
    let term = json!({ "__type": "StatByCoefficientCalculationPart", "mStat": stat, "mStatFormula": u64::from(stat == 2), "mCoefficient": ratio });
    json!({ "mItemCalculations": { "D": formula(json!([number(flat), term])) } })
}

#[test]
fn damage_of_every_attack_counts_in_full_and_of_one_now_and_then_by_a_third() {
    values(&hit("@D@ bonus magic damage"), data(&[("D", 45.0)]), r#"{"onHit":45}"#);
    values(&hit("@D@ bonus magic damage"), scaling(15.0, 0, 0.15), r#"{"onHit":30}"#);
    values("Your Energized Attack deals <magicDamage>@D@ bonus magic damage</magicDamage>.", data(&[("D", 40.0)]),
        r#"{"onHit":13.33}"#);
    values("Your next Attack deals <physicalDamage>@D@ plus 6% of your max Health</physicalDamage> as bonus damage.",
        data(&[("D", 70.0)]), r#"{"onHit":23.33}"#);
    values("Attacks deal an additional <physicalDamage>@D@ physical damage</physicalDamage> to minions.",
        data(&[("D", 5.0)]), r#"{"onHit":5}"#);
}

#[test]
fn damage_that_is_not_of_the_owners_attacks_does_not_count() {
    let five = || data(&[("D", 300.0)]);
    values("Damaging a champion deals <magicDamage>@D@ bonus magic damage</magicDamage>.", five(), "{}");
    values("Their next damaging attack deals <magicDamage>@D@ bonus magic damage</magicDamage>.", five(), "{}");
    values("Your next Attack against a Turret deals <trueDamage>@D@ bonus true damage</trueDamage>.", five(), "{}");
    values("When hit by an Attack, deal <magicDamage>@D@ magic damage</magicDamage> back.", five(), "{}");
}

#[test]
fn a_spellblade_counts_base_attack_damage_and_ability_power_four_times() {
    let blade = "<passive>Spellblade</passive><br>Your next Attack deals <magicDamage>@D@ bonus magic damage</magicDamage>.";
    values(blade, scaling(0.0, 2, 2.0), r#"{"spellblade":200}"#);
    let mut lich = scaling(0.0, 2, 0.75);
    lich["mItemCalculations"]["D"]["mFormulaParts"][0] =
        json!({ "__type": "StatByCoefficientCalculationPart", "mCoefficient": 0.45 });
    values(blade, lich, r#"{"spellblade":255}"#);
}

#[test]
fn damage_by_the_targets_health_adds_up_over_its_ticks() {
    let split = json!({ "mDataValues": [{ "mName": "M", "mValue": 9 }, { "mName": "R", "mValue": 6 }],
        "StringCalculations": { "S": { "MeleeResult": "@M@", "RangedResult": "@R@" } } });
    values("Attacks deal @S@% of enemy's current Health as bonus physical damage.", split, r#"{"targetHp":7.5}"#);
    values("Burn for <magicDamage>@A@% max Health magic damage</magicDamage> per second for @T@ seconds.",
        data(&[("A", 2.0), ("T", 3.0)]), r#"{"targetHp":6}"#);
    values("Gain @A@% of your max Health as damage.", data(&[("A", 2.0)]), "{}");
}

#[test]
fn increased_damage_reductions_penetration_and_multipliers() {
    values("Remaining bolts deal @A@% damage.", data(&[("A", 8.0)]), "{}");
    let two = || data(&[("A", 2.0), ("B", 6.0)]);
    values("Deal @A@% bonus damage, up to @B@%.", two(), r#"{"amp":6}"#);
    values("Enemies take @B@% more <magicDamage>magic damage</magicDamage>.", two(), r#"{"amp":6}"#);
    values("Mark them as @B@% Vulnerable.", two(), r#"{"amp":6}"#);
    values("Damage increases your Ability damage by @A@% for 6s. (stacks @B@ times).", two(), r#"{"amp":12}"#);
    values("Gain up to @B@% increased Attack Damage.", two(), "{}");
    values("Also deals <trueDamage>@B@% bonus true damage</trueDamage>.", two(), "{}");
    values("Reduces the target's Armor by @B@% for 6 seconds. (stacks @A@ times).", two(), r#"{"armorShred":12}"#);
    values("Reduces their Magic Resist by @B@%.", two(), r#"{"mrShred":6}"#);
    values("Grant @A@% Armor Penetration and Magic Penetration (up to @B@%).", two(), r#"{"penPct":6}"#);
    values("Increases your total Ability Power by @B@%.", two(), r#"{"apMult":6}"#);
}

fn flags(had: &[&str], body: &str, value: Value) -> Vec<String> {
    let had: OrderedMap<bool> = had.iter().map(|flag| (flag.to_string(), true)).collect();
    let effects = markup(body, value);
    let mut names: Vec<String> = refine_flags(&had, &effects, &effect_values(&effects)).keys().cloned().collect();
    names.sort();
    names
}

#[test]
fn the_full_texts_settle_the_flags_riots_short_texts_leave_open() {
    let none = || json!({});
    // Damage from the owner's own health is not damage by the target's health.
    assert_eq!(flags(&["maxHpDamage"], "Deal damage from your Health.", none()), Vec::<String>::new());
    assert_eq!(flags(&["armorShred"], "Reduces their Magic Resist.", none()), ["mrShred"]);
    assert_eq!(flags(&[], "Abilities burn enemies.", none()), ["burn"]);
    assert_eq!(flags(&[], "Abilities deal <magicDamage>@D@ magic damage</magicDamage> over @D@ seconds.", data(&[("D", 3.0)])), ["burn"]);
    assert_eq!(flags(&["healSelf"], "If you have not taken damage, restore Health.", none()), Vec::<String>::new());
    assert_eq!(flags(&[], "Then heal <health>@D@ Health</health>.", data(&[("D", 3.0)])), ["healSelf"]);
    assert_eq!(flags(&[], "Your damage executes champions below 5% Health.", none()), ["execute"]);
    assert_eq!(flags(&[], "Each bolt applies %i:OnHit% <OnHit>On-Hit</OnHit> effects.", none()), ["onHitAmp"]);
    assert_eq!(flags(&[], "Gain <scaleAD>@X@ bonus Attack Damage</scaleAD>.",
        json!({ "mItemCalculations": { "X": formula(json!([{ "__type": "AbilityResourceByCoefficientCalculationPart", "mCoefficient": 0.02 }])) } })),
        ["manaScaling"]);
}

#[test]
fn a_bonus_that_grows_with_a_condition_counts_as_half_of_its_maximum() {
    let most = || data(&[("D", 15.0)]);
    values("Deal up to @D@% bonus damage against champions based on their bonus Health.", most(), r#"{"amp":7.5}"#);
    values("Deal up to @D@% increased damage with Attacks, based on how far away the enemy is.", most(), r#"{"amp":7.5}"#);
    // What stacks up stays at its maximum for the fight.
    values("For each second in combat, deal @A@% bonus damage, up to @D@%.", data(&[("A", 2.0), ("D", 6.0)]), r#"{"amp":6}"#);
    values("Damage increases your Ability damage by @A@% for 6s. (stacks @D@ times).", data(&[("A", 3.0), ("D", 4.0)]),
        r#"{"amp":12}"#);
}

#[test]
fn a_bonus_against_a_weakened_target_counts_for_that_part_of_its_health() {
    let numbers = || data(&[("H", 40.0), ("D", 20.0)]);
    values("Magic damage strikes enemies below @H@% Health, dealing @D@% increased damage.", numbers(), r#"{"amp":8}"#);
    values("Deal @D@% increased damage to champions that are below @H@% maximum Health.", numbers(), r#"{"amp":8}"#);
    // The owner's own health says nothing of how long the target is weakened.
    values("While below @H@% Health, deal @D@% increased damage.", numbers(), r#"{"amp":20}"#);
    // A condition of one sentence leaves the bonus of another whole.
    values("Deal @D@% increased damage. Slow enemies below @H@% Health.", numbers(), r#"{"amp":20}"#);
}

#[test]
fn health_damage_of_an_empowered_attack_counts_by_a_third() {
    let split = json!({ "mDataValues": [{ "mName": "M", "mValue": 8 }, { "mName": "R", "mValue": 6 }],
        "StringCalculations": { "S": { "MeleeResult": "@M@", "RangedResult": "@R@" } } });
    values("Your Energized Attack deals @S@% target's Current Health as bonus physical damage.", split, r#"{"targetHp":2.33}"#);
    values("Every third Attack deals <magicDamage>@A@% max Health magic damage</magicDamage>.", data(&[("A", 9.0)]),
        r#"{"targetHp":3}"#);
}
