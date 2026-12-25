//! Item values for a build class: stat gold value, core bonuses, situational reasons, stacking.

use engine::old_items::{base_score, conflicts, core_bonus, late_item, situational};
use engine::{Defence, ItemStyle, Penetration, Threats};
use gamedata::Item;

use crate::common::{calm, champ, db, flag, item};

#[test]
fn a_marksman_values_crit_items_above_tank_items() {
    let db = db();
    let score = |name: &str| base_score(item(&db, name), ItemStyle::Marksman, champ(&db, "Jinx")).0;
    assert!(score("Infinity Edge") > score("Warmog's Armor"));
}

#[test]
fn proven_core_items_get_a_bonus_that_shrinks_down_the_list() {
    let db = db();
    let bonus = |name: &str, style| core_bonus(item(&db, name), style);
    assert!(bonus("Infinity Edge", ItemStyle::Marksman) > bonus("Kraken Slayer", ItemStyle::Marksman));
    assert_eq!(bonus("Infinity Edge", ItemStyle::Tank), 0.0);
}

#[test]
fn anti_heal_is_situational_against_healers_only() {
    let db = db();
    let grievous = db.items().iter().find(|i| i.category == "legendary" && flag(&db, i.id, "grievous")).unwrap();
    let asked = |t: &Threats| situational(grievous, ItemStyle::Bruiser, t).iter().any(|r| r.key == "build.grievous");
    assert!(asked(&Threats { healing: 0.6, ..calm() }));
    assert!(!asked(&calm()));
}

#[test]
fn penetration_goes_late_and_items_sharing_a_passive_do_not_stack() {
    let db = db();
    assert_eq!(late_item(item(&db, "Void Staff")), 2);
    let legendary = |i: &&Item| i.category == "legendary" && flag(&db, i.id, "grievous");
    let grievous: Vec<&Item> = db.items().iter().filter(legendary).collect();
    assert!(grievous.len() >= 2 && conflicts(grievous[0], &[grievous[1]]));
}

#[test]
fn in_a_match_the_enemies_real_stats_penetration_and_anti_heal_decide() {
    let db = db();
    let keys = |name: &str, style, t: &Threats| -> Vec<&str> {
        situational(item(&db, name), style, t).iter().filter(|r| r.v > 0.0).map(|r| r.key).collect()
    };
    let defence = |armor, mr| Some(Defence { armor, mr, hp: 2000.0 });
    let armored = Threats { tanks: 0.6, defence: defence(150.0, 50.0), ..calm() };
    assert_eq!(keys("Lord Dominik's Regards", ItemStyle::Marksman, &armored), ["build.penVsArmor"]);
    assert!(keys("Void Staff", ItemStyle::MageBurst, &armored).is_empty());
    let warded = Threats { defence: defence(60.0, 100.0), ..armored };
    assert_eq!(keys("Void Staff", ItemStyle::MageBurst, &warded), ["build.penVsMr"]);
    // Without live stats the tank share decides, as in champion select.
    let tanks = Threats { tanks: 0.6, ..calm() };
    assert_eq!(keys("Void Staff", ItemStyle::MageBurst, &tanks), ["build.penVsTanks"]);

    let value = |name: &str, t: &Threats| -> f64 {
        situational(item(&db, name), ItemStyle::Bruiser, t).iter().map(|r| r.v).sum()
    };
    let ad = Threats { ad: 0.8, ..calm() };
    let pierced = Threats { pen: Some(Penetration { armor: 1.0, magic: 0.0 }), ..ad.clone() };
    assert!(value("Randuin's Omen", &pierced) < value("Randuin's Omen", &ad));
    assert!(value("Bloodthirster", &Threats { anti_heal: Some(0.6), ..calm() }) < 0.0);
    let healing = Threats { healing: 0.6, ..calm() };
    let covered = Threats { ally_grievous: Some(true), ..healing.clone() };
    assert!(value("Thornmail", &covered) < value("Thornmail", &healing));
}
