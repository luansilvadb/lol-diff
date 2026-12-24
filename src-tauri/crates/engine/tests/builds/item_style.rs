//! The item style of a champion: its class unless its kit says otherwise.

use engine::builds::{class_of, item_style};
use engine::{Build, Db, ItemStyle};
use serde_json::json;

use crate::common::{self, champ, db, flag, name, stat, text};

fn style(db: &Db, id: &str) -> String {
    let c = champ(db, id);
    text(item_style(c, class_of(c, Some(&c.positions[0])), None))
}

fn build(db: &Db, id: &str) -> Build {
    common::build(db, json!({ "championId": id, "role": champ(db, id).positions[0] }))
}

fn total(db: &Db, build: &Build, key: &str) -> f64 {
    build.full.iter().map(|&i| stat(db, i, key)).sum()
}

fn names<'a>(db: &'a Db, build: &Build) -> Vec<&'a str> {
    build.full.iter().map(|&i| name(db, i)).collect()
}

#[test]
fn most_champions_keep_the_style_of_their_class() {
    let db = db();
    for (id, expected) in [
        ("Jinx", "marksman"), ("Caitlyn", "marksman"), ("Draven", "marksman"), ("Zed", "assassin-ad"),
        ("Darius", "bruiser"), ("Fiora", "bruiser"), ("Syndra", "mage-burst"), ("Azir", "mage-burst"),
        ("Malphite", "tank"), ("Lulu", "enchanter"),
    ] {
        assert_eq!(style(&db, id), expected, "{id}");
    }
    let mut unknown = champ(&db, "MasterYi").clone();
    assert!(unknown.scaling.take().is_some());
    let kept = item_style(&unknown, engine::BuildClass::AssassinAd, None);
    assert_eq!(kept, ItemStyle::AssassinAd);
}

#[test]
fn the_kit_decides_where_the_class_builds_wrongly() {
    let db = db();
    for id in ["MasterYi", "Belveth", "Vayne", "KogMaw", "Kalista"] {
        assert_eq!(style(&db, id), "onhit", "{id}");
    }
    for id in ["Yasuo", "Yone", "Tryndamere"] {
        assert_eq!(style(&db, id), "crit-fighter", "{id}");
    }
    // The game took the critical scaling off Gangplank's passive.
    assert_eq!(style(&db, "Gangplank"), "bruiser");
    for id in ["Kaisa", "Teemo"] {
        assert_eq!(style(&db, id), "ap-attacker", "{id}");
    }
    assert_eq!(style(&db, "Ezreal"), "caster-ad");
    assert_eq!(style(&db, "Akali"), "mage-burst");
}

#[test]
fn the_build_follows_the_style_attack_speed_and_on_hit_crit_ap_no_wasted_crit() {
    let db = db();
    let yi = build(&db, "MasterYi");
    assert_eq!(yi.style, ItemStyle::Onhit);
    assert!(total(&db, &yi, "as") >= 100.0 && total(&db, &yi, "lethality") == 0.0, "{:?}", names(&db, &yi));
    assert!(yi.full.iter().filter(|&&i| flag(&db, i, "onHitDamage")).count() >= 3);
    assert_eq!(name(&db, yi.boots.as_ref().unwrap().id), "Berserker's Greaves");
    let yasuo = build(&db, "Yasuo");
    assert!(total(&db, &yasuo, "crit") >= 50.0 && total(&db, &yasuo, "lethality") <= 10.0, "{:?}", names(&db, &yasuo));
    let akali = build(&db, "Akali");
    assert!(total(&db, &akali, "ap") >= 300.0 && total(&db, &akali, "ad") == 0.0, "{:?}", names(&db, &akali));
    let ezreal = build(&db, "Ezreal");
    assert!(names(&db, &ezreal).contains(&"Manamune") && total(&db, &ezreal, "crit") == 0.0, "{:?}", names(&db, &ezreal));
    // A bruiser gets no crit chance it cannot use.
    assert_eq!(total(&db, &build(&db, "Darius"), "crit"), 0.0);
}
