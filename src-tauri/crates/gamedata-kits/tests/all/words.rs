//! What the words of a tooltip change in a sheet, on a champion made up for each sentence: one
//! spell, on the key asked about, cast around the champion unless it is aimed along a line.

use gamedata::kit::{ControlKind, Kit, Mechanic, Slot, Target, Trigger};
use gamedata_kits::{read_champion, Strings};
use serde_json::json;

use super::common::ability;

fn champion(slot: Slot, targeting: &str, words: &str) -> Kit {
    let spell = |key: &str, targeting: &str| {
        let tooltip = json!({ "mLocKeys": { "keyTooltip": format!("tip_{key}") } });
        json!({ "__type": "SpellObject", "mSpell": {
            "mClientData": { "mTooltipData": tooltip }, "mTargetingTypeData": { "__type": targeting },
            "cooldownTime": [10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0],
            "DataValues": [{ "name": "Wait", "values": [3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0] }] } })
    };
    let keys = ["P", "Q", "W", "E", "R"];
    let mut file = json!({});
    for key in keys {
        file[format!("Probe/{key}")] = spell(key, if key == format!("{slot:?}") { targeting } else { "Self" });
    }
    file["Characters/Probe/CharacterRecords/Root"] = json!({
        "mCharacterPassiveSpell": "Probe/P", "spells": ["Probe/Q", "Probe/W", "Probe/E", "Probe/R"] });
    let entry = |key: &str| (format!("tip_{key}"), if key == format!("{slot:?}") { words } else { "Waits." });
    let strings = Strings::new(keys.into_iter().map(entry).map(|(key, words)| (key, words.to_string())));
    read_champion("probe", &file, &strings).unwrap_or_else(|error| panic!("{error}"))
}

const SHOTS: &str = "Swings around, <physicalDamage>100 physical damage</physicalDamage> per shot, ";

#[test]
fn shots_that_take_whoever_is_nearest_reach_one_enemy() {
    let target = |rest: &str| {
        let kit = champion(Slot::E, "Direction", &format!("{SHOTS}{rest}"));
        ability(&kit, Slot::E).target
    };
    assert_eq!(target("repeatedly firing at the nearest enemy."), Target::Single);
    assert_eq!(target("going through all it passes."), Target::Line);
}

#[test]
fn a_wait_written_as_what_is_left_of_it_after_a_takedown_is_a_refund() {
    let words = "Killing a unit reduces this Ability's Cooldown to @Wait@ seconds.";
    let kit = champion(Slot::W, "SelfAoe", words);
    let refunds = &ability(&kit, Slot::W).refunds;
    assert_eq!(refunds.len(), 1, "{refunds:?}");
    assert_eq!(refunds[0].on, Trigger::Takedown);
    let given = refunds[0].refund.seconds.as_ref().map(|seconds| seconds.value(1, 1, &|_| 0.0));
    assert_eq!(given, Some(7.0));
}

#[test]
fn a_control_on_all_but_the_marked_leaves_the_target_out_and_reaches_the_others() {
    let words = "Sweeps around for <physicalDamage>100 physical damage</physicalDamage> and \
                 <status>Knocks Back</status> all <keywordMajor>non-Challenged</keywordMajor> enemies.";
    let kit = champion(Slot::R, "SelfAoe", words);
    let own = &ability(&kit, Slot::R).controls;
    assert!(own.iter().all(|control| control.conditional), "{own:?}");
    let others = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Spreads { on, controls, .. } if *on == [Trigger::Hit(Slot::R)] => Some(controls),
        _ => None,
    });
    let others = others.unwrap_or_else(|| panic!("nothing spreads: {:?}", kit.mechanics));
    assert_eq!(others.len(), 1);
    assert_eq!((others[0].kind, others[0].conditional), (ControlKind::KnockBack, false));
}

#[test]
fn a_control_on_all_but_champions_reaches_nobody_of_them() {
    let words = "Sweeps around for <physicalDamage>100 physical damage</physicalDamage> and \
                 <status>Knocks Back</status> all non-champion enemies.";
    let kit = champion(Slot::R, "SelfAoe", words);
    assert!(!kit.mechanics.iter().any(|mechanic| matches!(mechanic, Mechanic::Spreads { .. })));
}
