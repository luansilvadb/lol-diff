//! Roles the client does not report (Practice Tool, custom games, the enemy team).

mod common;

use engine::roles::RolePick;
use engine::{infer_roles, team_notes};
use serde_json::json;

use common::{db, parse};

fn picks(champions: &[&str], first: i64) -> Vec<RolePick> {
    let pick = |(cell_id, id): (i64, &&str)| RolePick { cell_id, champion_id: Some(id.to_string()), role: None };
    (first..).zip(champions).map(pick).collect()
}

#[test]
fn enemy_roles_are_inferred_one_per_position() {
    let roles = infer_roles(&db(), &picks(&["Jinx", "Malphite", "Thresh", "LeeSin", "Ahri"], 0));
    let mut taken: Vec<&str> = roles.values().map(String::as_str).collect();
    taken.sort_unstable();
    assert_eq!(taken, ["BOTTOM", "JUNGLE", "MIDDLE", "SUPPORT", "TOP"]);
    assert_eq!(roles.get("0").map(String::as_str), Some("BOTTOM"));
    assert_eq!(roles.get("2").map(String::as_str), Some("SUPPORT"));
}

#[test]
fn roles_of_an_empty_enemy_team_are_inferred_as_none() {
    assert!(infer_roles(&db(), &[]).is_empty());
}

#[test]
fn allies_without_roles_get_inferred_roles() {
    let roles = infer_roles(&db(), &picks(&["Jinx", "Thresh"], 1));
    let listed: Vec<(&str, &str)> = roles.iter().map(|(cell, role)| (cell, role.as_str())).collect();
    assert_eq!(listed, [("1", "BOTTOM"), ("2", "SUPPORT")]);
}

#[test]
fn team_notes_for_allies_without_roles_still_hold_the_ally_composition() {
    let allies = ["Malphite", "Orianna", "Jinx", "Leona"].map(|id| json!({ "championId": id, "role": null }));
    let query = json!({ "me": { "championId": "Amumu", "role": "JUNGLE" }, "allies": allies, "enemies": [] });
    let notes = team_notes(&db(), &parse(query)).unwrap();
    assert!(notes.composition.allies.is_some(), "ally composition");
}
