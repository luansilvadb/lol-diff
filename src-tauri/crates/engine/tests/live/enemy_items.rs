//! How what the enemies bought and their score change the threat profile.

use engine::live::threat_weights;
use engine::{EnemyItems, EnemyScore, JsMap, ParamValue};
use serde_json::json;

use crate::common::{build, db, ids, name, parse};

#[test]
fn a_fed_enemy_weighs_more_in_the_threat_profile() {
    let db = db();
    let enemy_ids = ["Sion", "Warwick", "Akali", "Kalista", "Teemo"];
    let items = json!({
        "Sion": ids(&db, &["Bramble Vest"]), "Warwick": ids(&db, &["Pickaxe"]),
        "Akali": ids(&db, &["Lich Bane", "Shadowflame"]), "Kalista": ids(&db, &["Long Sword"]),
        "Teemo": ids(&db, &["Amplifying Tome"]),
    });
    let stats = json!({
        "Sion": { "deaths": 3 }, "Warwick": { "kills": 1, "deaths": 3 }, "Akali": { "kills": 9, "assists": 2 },
        "Kalista": { "deaths": 4 }, "Teemo": { "kills": 3, "deaths": 1 },
    });
    let bought: EnemyItems = parse(items.clone());
    let scores: JsMap<Option<EnemyScore>> = parse(stats.clone());
    let weights = threat_weights(&db, Some(&scores), Some(&bought));
    assert!(weights.get("Akali").unwrap() > &1.8 && weights.get("Kalista").unwrap() < &1.0);
    let b = build(&db, json!({
        "championId": "XinZhao", "enemyId": "Warwick", "role": "JUNGLE", "enemyIds": enemy_ids,
        "enemyItems": items, "enemyStats": stats,
    }));
    let akali = Some(&ParamValue::from("Akali"));
    let fed = |x: &engine::TextKey| x.key == "threat.fed" && x.params.as_ref().and_then(|p| p.get("enemy")) == akali;
    assert!(b.threats.iter().any(fed));
    assert_eq!(name(&db, b.boots.unwrap().id), "Mercury's Treads");
    assert!(threat_weights(&db, None, Some(&bought)).is_empty());
}
