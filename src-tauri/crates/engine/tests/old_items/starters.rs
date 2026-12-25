//! Starting items and boots, and the enemy threat profile they depend on.

use engine::builds::{analyze_threats, threat_lines};
use engine::old_items::{pick_boots, pick_starters};
use engine::{BuildClass, JsMap, TextKey};
use gamedata::Champion;

use crate::common::{champ, db, name};

#[test]
fn mages_start_with_dorans_ring_and_two_potions_junglers_with_a_pet() {
    let db = db();
    let mage = pick_starters(&db, BuildClass::MageBurst, Some("MIDDLE"), None);
    let named: Vec<(&str, u32)> = mage.iter().map(|s| (name(&db, s.id), s.count)).collect();
    assert_eq!(named, [("Doran's Ring", 1), ("Health Potion", 2)]);
    let jungler = pick_starters(&db, BuildClass::Bruiser, Some("JUNGLE"), None);
    let pet = name(&db, jungler[0].id);
    assert!(["Pup", "Hatchling", "Seedling"].iter().any(|kind| pet.contains(kind)), "{pet}");
}

#[test]
fn an_ap_heavy_team_calls_for_mercurys_treads() {
    let db = db();
    let enemies: Vec<&Champion> = ["Lux", "Brand", "Zyra"].iter().map(|id| champ(&db, id)).collect();
    let t = analyze_threats(Some(champ(&db, "Syndra")), &enemies, |_| 1.0);
    assert!(t.ap > 0.6);
    let boots = pick_boots(&db, BuildClass::Bruiser, &t, false).unwrap();
    assert_eq!(name(&db, boots.id), "Mercury's Treads");
}

#[test]
fn the_lane_opponent_counts_twice_and_a_fed_enemy_is_named() {
    let db = db();
    let t = analyze_threats(Some(champ(&db, "Zed")), &[champ(&db, "Lux")], |_| 1.0);
    assert!((t.ad - 2.0 / 3.0).abs() < 1e-9);
    let weights: JsMap<f64> = [("Zed".to_string(), 2.4)].into_iter().collect();
    let lines = threat_lines(&t, &weights);
    assert_eq!(lines[0].key, "threat.damageSplit");
    assert_eq!(lines.last(), Some(&TextKey::with("threat.fed", [("enemy", "Zed".into())])));
    assert!(threat_lines(&analyze_threats(None, &[], |_| 1.0), &JsMap::default()).is_empty());
}
