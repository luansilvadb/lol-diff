//! Penetration against what the enemies really have.

use engine::{Build, Db};
use serde_json::{json, Value};

use crate::common::{build, db, ids};

const ENEMIES: [&str; 5] = ["Caitlyn", "Malphite", "Sejuani", "Lux", "Leona"];

fn levels() -> Value {
    Value::Object(ENEMIES.iter().map(|e| (e.to_string(), json!(13))).collect())
}

fn armor_stack(db: &Db) -> Value {
    json!({
        "Malphite": ids(db, &["Thornmail", "Sunfire Aegis", "Randuin's Omen"]),
        "Sejuani": ids(db, &["Heartsteel", "Dead Man's Plate"]), "Leona": ids(db, &["Frozen Heart"]),
        "Caitlyn": ids(db, &["Infinity Edge"]), "Lux": ids(db, &["Luden's Echo"]),
    })
}

fn mr_stack(db: &Db) -> Value {
    json!({
        "Malphite": ids(db, &["Force of Nature", "Kaenic Rookern"]),
        "Sejuani": ids(db, &["Spirit Visage", "Abyssal Mask"]),
        "Leona": ids(db, &["Locket of the Iron Solari"]),
        "Caitlyn": ids(db, &["Infinity Edge"]), "Lux": ids(db, &["Luden's Echo"]),
    })
}

fn reasons(b: &Build) -> Vec<&str> {
    b.core.iter().chain(&b.situational).flat_map(|x| x.reasons.iter().map(|r| r.key.as_str())).collect()
}

#[test]
fn penetration_follows_what_the_enemies_actually_stack() {
    let db = db();
    let of = |champion: &str, lane: &str, role: &str, items: Value| {
        build(&db, json!({
            "championId": champion, "enemyId": lane, "enemyIds": ENEMIES, "role": role,
            "enemyLevels": levels(), "enemyStats": {}, "enemyItems": items,
        }))
    };
    let vs_armor = of("Jinx", "Caitlyn", "BOTTOM", armor_stack(&db));
    assert!(reasons(&vs_armor).contains(&"build.penVsArmor"));
    assert!(vs_armor.threats.iter().any(|x| x.key == "threat.defence"));
    // Magic resist stacking is no reason for armour penetration.
    assert!(!reasons(&of("Jinx", "Caitlyn", "BOTTOM", mr_stack(&db))).contains(&"build.penVsArmor"));
    assert!(reasons(&of("Syndra", "Lux", "MIDDLE", mr_stack(&db))).contains(&"build.penVsMr"));
    assert!(!reasons(&of("Syndra", "Lux", "MIDDLE", armor_stack(&db))).contains(&"build.penVsMr"));
}
