//! The full item effects: their texts, their numbers and the flags they settle.

mod common;

use gamedata::{ItemEffectText, OrderedMap};
use gamedata_builder::assemble::items;
use gamedata_builder::js::stringify;
use gamedata_builder::model::MerakiItem;
use gamedata_builder::text::{effect_texts, effect_values, refine_flags};
use serde_json::json;

use common::*;

fn effect(name: &str, text: &str) -> ItemEffectText {
    ItemEffectText { name: name.into(), text: text.into(), active: None }
}

#[track_caller]
fn values(name: &str, text: &str, expected: &str) {
    assert_eq!(stringify(&effect_values(&[effect(name, text)])).unwrap(), expected);
}

#[test]
fn passives_and_actives_become_plain_texts() {
    let item: MerakiItem = serde_json::from_value(json!({
        "passives": [{ "name": "Fray", "effects": "Basic attacks deal {{as|45 '''bonus''' magic damage}} [[on-hit]]." }, { "name": "Empty", "effects": "" }],
        "active": [{ "name": "Time Stop", "effects": "Put yourself in [[stasis]]." }],
    }))
    .unwrap();
    let mut stop = effect("Time Stop", "Put yourself in stasis.");
    stop.active = Some(true);
    assert_eq!(effect_texts(Some(&item)), [effect("Fray", "Basic attacks deal 45 bonus magic damage on-hit."), stop]);
    assert!(effect_texts(None).is_empty());
}

#[test]
fn damage_of_attacks_every_attack_ap_ratio_an_empowered_attack_now_and_then() {
    values("Fray", "Basic attacks deal 45 bonus magic damage on-hit.", r#"{"onHit":45}"#);
    values("Icathian Bite", "Basic attacks deal 15 (+ 15% AP) bonus magic damage on-hit.", r#"{"onHit":30}"#);
    values(
        "Bring It Down",
        "At 2 stacks, the next basic attack consumes all stacks to deal 150–200 (melee) / 120–160 (ranged) bonus physical damage on-hit.",
        r#"{"onHit":52.5}"#,
    );
    // Not the owner's attacks on champions.
    values("Echo", "Dealing ability damage deals 75 (+ 5% AP) bonus magic damage.", "{}");
    values("Sabotage", "empowering your next basic attack against a turret to deal 300 bonus true damage.", "{}");
}

#[test]
fn spellblade_target_health_increased_damage_resistance_reduction_and_multipliers() {
    values(
        "Spellblade",
        "your next basic attack within 10 seconds deals 200% base AD bonus physical damage on-hit",
        r#"{"spellblade":200}"#,
    );
    values("Spellblade", "your next basic attack deals 75% base AD (+ 40% AP) bonus magic damage on-hit", r#"{"spellblade":235}"#);
    values(
        "Mist's Edge",
        "Basic attacks deal bonus physical damage on-hit equal to 9% (melee) / 6% (ranged) of the target's current health.",
        r#"{"targetHp":7.5}"#,
    );
    values(
        "Torment",
        "causing them to take 1% of the target's maximum health magic damage every 0.5 seconds over 3 seconds",
        r#"{"targetHp":6}"#,
    );
    values("Suffering", "deal 2% increased damage, stacking up to 3 times for a total of 6%.", r#"{"amp":6}"#);
    // The percentage of the damage, not another one of the same sentence.
    values(
        "Mana Made Real",
        "you gain 15% (+ 0.5% per 100 bonus mana) increased ability damage; and your cooldowns progress 30% faster.",
        r#"{"amp":15}"#,
    );
    values("Carve", "Each stack inflicts 6% armor reduction, up to 30% at 5 stacks.", r#"{"armorShred":30}"#);
    values("Vile Decay", "Each stack inflicts 7.5% magic resistance reduction, up to 30% at 4 stacks.", r#"{"mrShred":30}"#);
    values("Magical Opus", "Increase your ability power by 30%.", r#"{"apMult":30}"#);
}

#[test]
fn the_full_texts_settle_the_flags_riots_short_texts_leave_open() {
    let flags = |base: &[&str], text: &str| {
        let base: OrderedMap<bool> = base.iter().map(|flag| (flag.to_string(), true)).collect();
        let effects = [effect("", text)];
        let mut names: Vec<String> = refine_flags(&base, &effects, &effect_values(&effects)).keys().cloned().collect();
        names.sort();
        names
    };
    // Damage from the owner's own health is not damage by the target's health.
    assert_eq!(flags(&["maxHpDamage"], "Basic attacks deal 100 bonus physical damage on-hit and slow."), ["onHitDamage"]);
    assert_eq!(flags(&["armorShred"], "Each stack inflicts 7.5% magic resistance reduction, up to 30% at 4 stacks."), ["mrShred"]);
    assert_eq!(flags(&[], "Dealing ability damage burns enemies."), ["burn"]);
    assert_eq!(flags(&[], "If you would leave a champion below 5% of their maximum health, execute them."), ["execute"]);
}

#[test]
fn an_item_keeps_riots_stats_and_gets_its_effects_only_when_meraki_lists_it() {
    let riot = json!({ "name": "Test Blade", "tags": [], "maps": { "11": true },
        "gold": { "base": 3000, "total": 3000, "sell": 2100, "purchasable": true },
        "description": "<mainText><stats><attention>40</attention> Attack Damage</stats><br><passive>Carve</passive><br>reduces the target's Armor.</mainText>" });
    let meraki = serde_json::from_value::<MerakiItem>(json!({ "stats": { "attackDamage": { "flat": 99 } }, "active": [],
        "passives": [{ "name": "Carve", "effects": "Each stack inflicts 6% armor reduction, up to 30% at 5 stacks." }] }));
    let all = [("9001".to_string(), parsed_item(riot))].into_iter().collect();
    let known = [("9001".to_string(), meraki.unwrap())].into_iter().collect();
    let with_effects = &items(&all, &known).unwrap()[0];
    assert_eq!(with_effects.features.stats["ad"], 40.0);
    assert_eq!(stringify(&with_effects.features.values).unwrap(), r#"{"armorShred":30}"#);
    assert_eq!(with_effects.effects.as_ref().unwrap()[0].name, "Carve");
    let bare = &items(&all, &Default::default()).unwrap()[0];
    assert!(bare.features.flags["armorShred"] && bare.features.values.is_none() && bare.effects.is_none());
}
