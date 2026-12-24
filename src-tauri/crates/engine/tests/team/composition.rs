//! The style of a team and how to play it.

use engine::team::{team_composition, Composition};
use engine::ParamValue;
use gamedata::Champion;
use serde_json::json;

use crate::common::db;
use crate::invented::*;

fn of(team: &[Champion]) -> Composition {
    team_composition(&team.iter().collect::<Vec<_>>()).expect("a composition")
}

fn champ_param(line: &engine::TextKey) -> Option<&ParamValue> {
    line.params.as_ref().and_then(|p| p.get("champ"))
}

#[test]
fn fewer_than_three_known_champions_give_no_composition() {
    assert_eq!(team_composition(&[&tank(), &diver()]), None);
}

#[test]
fn a_team_with_two_engagers_is_an_engage_team_led_by_the_first_of_them() {
    let comp = of(&[tank(), diver(), plain()]);
    assert_eq!(comp.style, "ENGAGE");
    assert_eq!(comp.plan[1].key, "comp.plan.ENGAGE.2");
    assert_eq!(champ_param(&comp.plan[1]), Some(&ParamValue::from("Ornn")));
}

#[test]
fn a_marksman_with_an_enchanter_is_a_protect_team_around_the_marksman() {
    let comp = of(&[enchanter(), marksman(), plain()]);
    assert_eq!(comp.style, "PROTECT");
    assert_eq!(champ_param(&comp.plan[0]), Some(&ParamValue::from("Ash")));
}

#[test]
fn marksmen_without_anyone_to_protect_them_are_not_a_protect_team() {
    let second = champion("Jinx", json!({ "archetypes": ["MARKSMAN"], "attackType": "RANGED" }));
    assert_eq!(of(&[marksman(), second, plain()]).style, "MIXED");
}

#[test]
fn a_team_with_two_long_range_ranged_champions_is_a_poke_team() {
    assert_eq!(of(&[artillery(), long_range(), plain()]).style, "POKE");
}

#[test]
fn a_catcher_with_an_assassin_is_a_pick_team() {
    assert_eq!(of(&[catcher(), assassin(), plain()]).style, "PICK");
}

#[test]
fn skirmishers_split_push_even_when_they_are_tagged_as_assassins() {
    let duelist = champion("Fiora", json!({ "archetypes": ["ASSASSIN", "SKIRMISHER"] }));
    let splitter = champion("Tryndamere", json!({ "archetypes": ["SKIRMISHER"] }));
    assert_eq!(of(&[duelist, splitter, plain()]).style, "SPLIT");
}

#[test]
fn a_tie_between_styles_goes_to_the_earlier_style() {
    assert_eq!(of(&[tank(), diver(), catcher(), assassin()]).style, "ENGAGE");
}

#[test]
fn a_team_where_no_style_has_two_members_is_mixed_with_a_two_line_plan() {
    let comp = of(&[tank(), assassin(), plain()]);
    assert_eq!(comp.style, "MIXED");
    let keys: Vec<&str> = comp.plan.iter().map(|l| l.key.as_str()).collect();
    assert_eq!(keys, ["comp.plan.MIXED.1", "comp.plan.MIXED.2"]);
    assert!(comp.plan.iter().all(|l| l.params.as_ref().is_some_and(|p| p.is_empty())));
}

#[test]
fn a_detected_style_has_a_three_line_plan_and_an_enemy_line() {
    let comp = of(&[artillery(), long_range(), plain()]);
    assert_eq!(comp.plan.len(), 3);
    assert_eq!(comp.enemy_line.key, "comp.enemy.POKE");
    assert_eq!(champ_param(&comp.enemy_line), Some(&ParamValue::from("Xerath")));
}

#[test]
fn every_champion_in_the_database_fits_a_composition() {
    let db = db();
    let champions = db.champions();
    let styles = ["ENGAGE", "PROTECT", "POKE", "PICK", "SPLIT", "MIXED"];
    for (i, c) in champions.iter().enumerate() {
        let team: Vec<&Champion> = [c].into_iter().chain(champions.iter().skip(i + 1).take(2)).collect();
        if let Some(comp) = team_composition(&team) {
            assert!(styles.contains(&comp.style.as_str()), "{}", c.id);
        }
    }
}
