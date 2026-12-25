//! Item synergies: what an item is worth next to the items already chosen.

use engine::old_items::{synergy, synergy_score};
use engine::{Db, ItemStyle};
use gamedata::Item;
use serde_json::json;

use crate::common::{build, db, id, item, stat};

fn chosen<'a>(db: &'a Db, names: &[&str]) -> Vec<&'a Item> {
    names.iter().map(|name| item(db, name)).collect()
}

fn keys(db: &Db, name: &str, with: &[&str], style: ItemStyle) -> Vec<&'static str> {
    let reasons = synergy(item(db, name), &chosen(db, with), style);
    reasons.iter().filter(|r| r.v > 0.0).map(|r| r.key).collect()
}

fn score(db: &Db, name: &str, with: &[&str], style: ItemStyle) -> f64 {
    synergy_score(item(db, name), &chosen(db, with), style)
}

#[test]
fn crit_damage_pays_off_only_with_crit_chance_and_crit_over_100_is_wasted() {
    let db = db();
    let marksman = ItemStyle::Marksman;
    let ie = |with: &[&str]| score(&db, "Infinity Edge", with, marksman);
    assert!(ie(&[]) < 0.0);
    assert!(ie(&["Yun Tal Wildarrows", "Phantom Dancer"]) > ie(&["Phantom Dancer"]));
    assert_eq!(keys(&db, "Infinity Edge", &["Phantom Dancer", "The Collector"], marksman), ["build.synCrit"]);
    let four = ["Phantom Dancer", "The Collector", "Lord Dominik's Regards", "Runaan's Hurricane"];
    assert!(score(&db, "Rapid Firecannon", &four, marksman) < 0.0);
    // A class that does not use crit gets nothing from it.
    assert_eq!(score(&db, "Infinity Edge", &["Phantom Dancer"], ItemStyle::Bruiser), 0.0);
}

#[test]
fn attack_speed_and_on_hit_damage_raise_each_other() {
    let db = db();
    let marksman = ItemStyle::Marksman;
    assert_eq!(keys(&db, "Kraken Slayer", &["Phantom Dancer"], marksman), ["build.synOnHit"]);
    assert!(keys(&db, "Kraken Slayer", &[], marksman).is_empty());
    let dancer = |with: &[&str]| score(&db, "Phantom Dancer", with, marksman);
    assert!(dancer(&["Kraken Slayer", "Wit's End"]) > dancer(&["Kraken Slayer"]));
}

#[test]
fn percentage_penetration_and_ap_multipliers_scale_the_damage_already_bought() {
    let db = db();
    let mage = ItemStyle::MageBurst;
    assert!(score(&db, "Void Staff", &[], mage) < 0.0);
    assert_eq!(keys(&db, "Void Staff", &["Shadowflame", "Luden's Echo"], mage), ["build.synPen"]);
    assert_eq!(keys(&db, "Rabadon's Deathcap", &["Shadowflame"], mage), ["build.synAp"]);
    let dominik = keys(&db, "Lord Dominik's Regards", &["Infinity Edge"], ItemStyle::Marksman);
    assert_eq!(dominik, ["build.synCrit", "build.synPen"]);
    let youmuu = keys(&db, "Youmuu's Ghostblade", &["Profane Hydra"], ItemStyle::AssassinAd);
    assert_eq!(youmuu, ["build.synLethality"]);
}

#[test]
fn a_build_is_picked_item_by_item_around_what_is_already_owned() {
    let db = db();
    let kraken = id(&db, "Kraken Slayer");
    let request = json!({
        "championId": "Jinx", "enemyId": "Caitlyn", "enemyIds": ["Caitlyn"], "role": "BOTTOM",
        "ownedItems": [kraken], "gold": 0,
    });
    let b = build(&db, request);
    assert_eq!(b.full[0], kraken);
    // Infinity Edge comes with a reason once there is crit to multiply.
    let ie = b.core.iter().find(|c| c.id == id(&db, "Infinity Edge"));
    assert!(ie.is_none_or(|c| c.reasons.iter().any(|r| r.key == "build.synCrit")));
    assert!(b.next.value().is_some_and(|next| next.reasons.is_some()));
    let crit: f64 = b.full.iter().map(|&i| stat(&db, i, "crit")).sum();
    assert!(crit <= 100.0, "crit {crit}");
}
