//! The items follow the style of the champion.

use engine::{Build, Db, ItemStyle};
use serde_json::json;

use crate::common::{self, champ, db, flag, name, stat};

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
