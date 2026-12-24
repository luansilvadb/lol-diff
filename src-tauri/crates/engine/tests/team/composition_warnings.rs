//! The gaps of a team.

use engine::team::team_composition;
use gamedata::Champion;
use serde_json::json;

use crate::invented::*;

fn warns(team: &[Champion], key: &str) -> bool {
    let comp = team_composition(&team.iter().collect::<Vec<_>>()).expect("a composition");
    comp.warnings.iter().any(|w| w.key == key)
}

fn ap(id: &str) -> Champion {
    champion(id, json!({ "damageType": "AP" }))
}

#[test]
fn a_team_without_a_tank_warns_about_the_missing_frontline() {
    assert!(warns(&[plain(), assassin(), marksman()], "comp.warn.noFrontline"));
}

#[test]
fn a_tanky_vanguard_removes_the_frontline_warning() {
    assert!(!warns(&[tank(), assassin(), marksman()], "comp.warn.noFrontline"));
}

#[test]
fn an_ad_team_with_a_low_damage_ap_enchanter_warns_about_physical_damage() {
    let lulu = champion("Lulu", json!({ "archetypes": ["ENCHANTER"], "damageType": "AP", "ratings": { "damage": 1 } }));
    assert!(warns(&[plain(), assassin(), marksman(), lulu], "comp.warn.physicalOnly"));
}

#[test]
fn an_all_ap_team_warns_about_magic_damage() {
    assert!(warns(&[artillery(), ap("PlainAp"), ap("Annie")], "comp.warn.magicOnly"));
}

#[test]
fn a_team_with_both_damage_types_gets_no_damage_warning() {
    let team = [artillery(), plain(), assassin()];
    assert!(!warns(&team, "comp.warn.physicalOnly") && !warns(&team, "comp.warn.magicOnly"));
}

#[test]
fn a_team_without_engagers_or_catchers_warns_about_the_missing_engage() {
    assert!(warns(&[plain(), assassin(), marksman()], "comp.warn.noEngage"));
}

#[test]
fn a_catcher_counts_as_engage() {
    assert!(!warns(&[plain(), assassin(), catcher()], "comp.warn.noEngage"));
}

#[test]
fn a_team_with_one_crowd_control_champion_warns_about_low_crowd_control() {
    assert!(warns(&[cc_mage(), plain(), marksman()], "comp.warn.lowCC"));
}

#[test]
fn two_crowd_control_champions_remove_the_low_crowd_control_warning() {
    assert!(!warns(&[cc_mage(), catcher(), marksman()], "comp.warn.lowCC"));
}
