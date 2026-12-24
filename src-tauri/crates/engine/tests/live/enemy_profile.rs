//! The enemies' real stats and item effects in a running match.

use engine::live::{enemy_defence, enemy_effects, stat_at};
use engine::{Build, BuildRequest, Db, Defence, JsMap, Penetration};
use serde_json::{json, Value};

use crate::common::{build, db, ids, parse, stat};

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

fn defence(db: &Db, mut request: Value) -> Option<Defence> {
    request["championId"] = json!("Jinx");
    enemy_defence(db, &parse::<BuildRequest>(request))
}

fn reasons(b: &Build) -> Vec<&str> {
    b.core.iter().chain(&b.situational).flat_map(|x| x.reasons.iter().map(|r| r.key.as_str())).collect()
}

#[test]
fn a_stat_grows_with_the_level_and_nothing_is_known_without_levels() {
    let db = db();
    assert_eq!(stat_at(40.0, 5.0, 1.0), 40.0);
    assert!((stat_at(40.0, 5.0, 18.0) - 125.0).abs() < 0.01);
    assert_eq!(defence(&db, json!({ "enemyItems": armor_stack(&db) })), None);
}

#[test]
fn enemy_defence_comes_from_champion_level_and_items_the_lane_opponent_counted_twice() {
    let db = db();
    let malphite = &db.champion("Malphite").unwrap().stats;
    let thornmail = ids(&db, &["Thornmail"]);
    let request = json!({ "enemyLevels": { "Malphite": 13 }, "enemyItems": { "Malphite": thornmail } });
    let alone = defence(&db, request).unwrap();
    let grown = stat_at(malphite["armor"], malphite["armorperlevel"], 13.0);
    assert_eq!(alone.armor, (grown + stat(&db, thornmail[0], "armor") + 0.5).floor());
    let plain = defence(&db, json!({ "enemyLevels": levels(), "enemyItems": armor_stack(&db) })).unwrap();
    let request = json!({ "enemyLevels": levels(), "enemyItems": armor_stack(&db), "enemyId": "Malphite" });
    let vs_tank = defence(&db, request).unwrap();
    let warded = defence(&db, json!({ "enemyLevels": levels(), "enemyItems": mr_stack(&db) })).unwrap();
    assert!(vs_tank.armor > plain.armor && plain.armor > warded.armor);
}

#[test]
fn enemy_item_passives_are_read_anti_heal_shields_penetration() {
    let db = db();
    let items = parse(json!({
        "A": ids(&db, &["Thornmail"]), "B": ids(&db, &["Sterak's Gage", "Lord Dominik's Regards"]),
        "C": ids(&db, &["Void Staff"]), "D": ids(&db, &["Bloodthirster"]),
    }));
    let weights: JsMap<f64> = [("B".to_string(), 2.0)].into_iter().collect();
    let e = enemy_effects(&db, Some(&items), &weights);
    assert_eq!((e.anti_heal, e.shields, e.healers), (0.25, 0.5, 0.25));
    assert_eq!(e.pen, Penetration { armor: 0.4, magic: 0.2 });
    assert_eq!(enemy_effects(&db, None, &JsMap::default()).pen, Penetration { armor: 0.0, magic: 0.0 });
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
