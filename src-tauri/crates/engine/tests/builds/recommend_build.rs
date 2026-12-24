//! Whole builds on the test database.

use std::collections::HashSet;

use engine::{Build, BuildClass, ParamValue};
use serde_json::json;

use crate::common::{build, db, flag, name};

#[test]
fn builds_have_starters_boots_core_and_six_slot_full_build() {
    let db = db();
    for (c, e, role) in [
        ("Jinx", "Caitlyn", "BOTTOM"), ("Malphite", "Darius", "TOP"), ("Lulu", "Blitzcrank", "SUPPORT"),
        ("Syndra", "Ahri", "MIDDLE"), ("Vi", "LeeSin", "JUNGLE"),
    ] {
        let b = build(&db, json!({ "championId": c, "enemyId": e, "enemyIds": [e], "role": role }));
        assert!(!b.starters.is_empty(), "{c} starters");
        assert!(b.boots.is_some_and(|boots| db.item(boots.id).is_some()), "{c} boots");
        assert_eq!(b.core.len(), 3, "{c} core");
        assert_eq!(b.full.iter().collect::<HashSet<_>>().len(), b.full.len(), "{c} unique items");
        assert_eq!(b.full.len(), 5, "{c} full build");
    }
}

#[test]
fn anti_heal_is_suggested_against_healers() {
    let db = db();
    let enemies = ["Aatrox", "Soraka", "Vladimir", "Warwick", "Yuumi"];
    let b = build(&db, json!({ "championId": "Darius", "enemyId": "Aatrox", "enemyIds": enemies, "role": "TOP" }));
    assert!(b.core.iter().chain(&b.situational).any(|x| flag(&db, x.id, "grievous")));
}

#[test]
fn in_game_owned_items_stay_next_purchase_is_not_owned_enemy_items_shift_threats() {
    let db = db();
    let base = json!({
        "championId": "Jinx", "enemyId": "Caitlyn", "role": "BOTTOM",
        "enemyIds": ["Caitlyn", "Malphite", "Zed", "Lux", "LeeSin"],
    });
    let plain = build(&db, base.clone());
    let owned = [3032, 3006];
    let mut request = base;
    request["ownedItems"] = json!(owned);
    request["enemyItems"] = json!({ "Lux": [6655, 3089, 3157], "Zed": [3089], "Malphite": [3157] });
    let live = build(&db, request);
    assert!(live.full.contains(&3032));
    assert!(live.next.value().is_some_and(|next| !owned.contains(&next.id)));
    assert!(live.threats.iter().any(|x| x.key == "threat.fromItems"));
    let ap = |b: &Build| {
        let split = b.threats.iter().find(|x| x.key == "threat.damageSplit").unwrap();
        match split.params.as_ref().unwrap().get("ap") {
            Some(ParamValue::Number(Some(ap))) => *ap,
            other => panic!("no AP share: {other:?}"),
        }
    };
    assert!(ap(&live) > ap(&plain));
}

#[test]
fn fighters_tagged_tank_build_as_bruisers() {
    let db = db();
    let enemies = ["Sion", "Warwick", "Akali", "Kalista", "Teemo"];
    let request = json!({ "championId": "XinZhao", "enemyId": "Warwick", "role": "JUNGLE", "enemyIds": enemies });
    let b = build(&db, request);
    assert_eq!(b.cls, BuildClass::Bruiser);
    assert_eq!(name(&db, b.starters[0].id), "Scorchclaw Pup");
    assert_eq!(b.runes.unwrap().selected_perk_ids[0], 8010);
    assert!(b.full.iter().filter(|&&i| flag(&db, i, "grievous")).count() <= 1);
    assert_eq!(build(&db, json!({ "championId": "Zac", "role": "JUNGLE" })).cls, BuildClass::Tank);
}

#[test]
fn a_build_without_enemies_is_still_complete() {
    let db = db();
    let request = json!({
        "championId": "Ahri", "enemyId": null, "enemyIds": [], "role": "MIDDLE",
        "enemyItems": {}, "enemyStats": {}, "ownedItems": [], "gold": 500,
    });
    let b = build(&db, request);
    assert!(!b.core.is_empty() && !b.starters.is_empty(), "core and starters");
}
