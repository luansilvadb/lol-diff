//! Each kind of formula of the game's item records, as the player reads it.

mod common;

use gamedata_builder::text::{hashed, Unsolved};
use serde_json::{json, Value};

use common::*;

// "X" is the formula; the other names are what formulas refer to.
fn with(formula_x: Value) -> gamedata_builder::model::GameItem {
    let mut value = data(&[("Bonus", 5.0), ("Ratio", 0.4)]);
    value["mItemCalculations"] = json!({ "X": formula_x, "Base": formula(json!([number(30.0)])),
        "Small": formula(json!([number(5.0)])) });
    record(value)
}

#[track_caller]
fn reads(parts: Value, expected: &str) {
    assert_eq!(read("@X@", &with(formula(parts)), "en"), expected);
}

fn unsolved(node: Value) -> Unsolved {
    effects_of("@X@", &with(node), "en").unwrap_err()
}

#[test]
fn numbers_and_data_values_add_up() {
    reads(json!([number(10.0), { "__type": "NamedDataValueCalculationPart", "mDataValue": "Bonus" }]), "15");
}

#[test]
fn stats_say_which_and_whose_share() {
    reads(json!([{ "__type": "StatByNamedDataValueCalculationPart", "mStat": 2, "mStatFormula": 2, "mDataValue": "Ratio" }]),
        "(40% of bonus Attack Damage)");
    // Neither stat nor formula written: all of the ability power.
    reads(json!([number(20.0), { "__type": "StatByCoefficientCalculationPart", "mCoefficient": 0.02 }]), "20 (+ 2% of Ability Power)");
    reads(json!([{ "__type": "StatBySubPartCalculationPart", "mStat": 12, "mSubpart": number(0.03) }]), "(3% of max Health)");
    reads(json!([{ "__type": "AbilityResourceByCoefficientCalculationPart", "mCoefficient": 0.02, "mStatFormula": 2 }]),
        "(2% of bonus Mana)");
}

#[test]
fn values_that_grow_with_the_level_show_the_range() {
    reads(json!([{ "__type": "ByCharLevelBreakpointsCalculationPart", "mLevel1Value": 150,
        "mBreakpoints": [{ "mLevel": 9, "mBonusPerLevelAtAndAfter": 5 }] }]), "150 to 200 (by level)");
    reads(json!([{ "__type": "ByCharLevelBreakpointsCalculationPart", "mLevel1Value": 6, "mBreakpoints":
        [{ "mLevel": 11, "mAdditionalBonusAtThisLevel": 1 }, { "mLevel": 14, "mAdditionalBonusAtThisLevel": 1 }] }]),
        "6 to 8 (by level)");
    // A breakpoint that names no step stops the growth: seven steps of 1, then none.
    reads(json!([{ "__type": "ByCharLevelBreakpointsCalculationPart", "mLevel1Value": 10, "mInitialBonusPerLevel": 1,
        "mBreakpoints": [{ "mLevel": 9 }] }]), "10 to 17 (by level)");
    reads(json!([{ "__type": "ByCharLevelInterpolationCalculationPart", "mStartValue": 80, "mEndValue": 250 }]),
        "80 to 250 (by level)");
}

#[test]
fn products_sums_and_limits() {
    let power = json!({ "__type": "StatByCoefficientCalculationPart", "mCoefficient": 0.1 });
    reads(json!([{ "__type": "ProductOfSubPartsCalculationPart", "mPart1": number(2.0), "mPart2": power }]),
        "(20% of Ability Power)");
    reads(json!([{ "__type": "SumOfSubPartsCalculationPart", "mSubparts": [number(1.0), number(2.0)] }]), "3");
    reads(json!([{ "__type": "ClampSubPartsCalculationPart", "mFloor": 10, "mCeiling": 20, "mSubparts": [number(30.0)] }]), "20");
}

#[test]
fn melee_and_ranged_owners_get_both_values() {
    let mut smaller = formula(json!([number(100.0)]));
    smaller["__type"] = json!("{e9a3c91d}");
    smaller["mRangedMultiplier"] = number(0.8);
    assert_eq!(read("@X@", &with(smaller), "en"), "100 melee / 80 ranged");
    let chosen = json!({ "__type": "GameCalculationConditional", "mDefaultGameCalculation": "Base",
        "mConditionalGameCalculation": "Small",
        "mConditionalCalculationRequirements": { "__type": "IsRangedCastRequirement" } });
    assert_eq!(read("@X@", &with(chosen), "pt-BR"), "30 corpo a corpo / 5 à distância");
    let mut value = data(&[("AMelee", 15.0), ("ARanged", 10.0)]);
    value["StringCalculations"] = json!({ "Split": { "MeleeResult": "@AMelee@", "RangedResult": "@ARanged@" } });
    assert_eq!(read("@Split@%", &record(value), "en"), "15% melee / 10% ranged");
}

#[test]
fn a_formula_built_on_another_and_one_shown_as_a_percentage() {
    let half = json!({ "__type": "GameCalculationModified", "mModifiedGameCalculation": "Base", "mMultiplier": number(0.5) });
    assert_eq!(read("@X@", &with(half), "en"), "15");
    let mut share = formula(json!([number(0.15)]));
    share["mDisplayAsPercent"] = json!(true);
    assert_eq!(read("@X@", &with(share), "en"), "15%");
}

#[test]
fn names_stored_as_hashes_are_found() {
    assert_eq!(hashed("Damage"), hashed("damage"));
    let mut value = data(&[(&hashed("Damage"), 40.0)]);
    let by_hash = json!({ "__type": "NamedDataValueCalculationPart", "mDataValue": hashed("Damage") });
    value["mItemCalculations"] = json!({ hashed("Total"): formula(json!([by_hash])) });
    let record = record(value);
    assert_eq!(read("@Damage@ and @Total@", &record, "en"), "40 and 40");
}

#[test]
fn what_only_a_match_knows_and_what_this_code_does_not_know_stay_unsolved() {
    for kind in ["BuffCounterByCoefficientCalculationPart", "ByItemEpicnessCountCalculationPart"] {
        assert!(matches!(unsolved(formula(json!([{ "__type": kind }]))), Unsolved::Other(_)), "{kind}");
    }
    let requirement = json!({ "__type": "GameCalculationConditional", "mDefaultGameCalculation": "Base",
        "mConditionalGameCalculation": "Small", "mConditionalCalculationRequirements": { "__type": "HasBuff" } });
    assert!(matches!(unsolved(requirement), Unsolved::Other(_)));
    for new in [formula(json!([{ "__type": "NewPart" }])), json!({ "__type": "NewCalculation" }),
        formula(json!([{ "__type": "StatByCoefficientCalculationPart", "mStat": 99, "mCoefficient": 1 }]))]
    {
        assert!(matches!(unsolved(new), Unsolved::UnknownType(_)));
    }
}
