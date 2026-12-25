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

// The picks the app makes for the allies (core/lcu/champselect.ts): the player holds the lane
// assigned or chosen, and nobody else is sent in it.
fn lanes(seats: [(Option<&str>, Option<&str>); 5]) -> Vec<String> {
    let team: Vec<RolePick> = (0..)
        .zip(seats)
        .map(|(cell_id, (champion, role))| RolePick { cell_id, champion_id: champion.map(Into::into), role: role.map(Into::into) })
        .collect();
    let roles = infer_roles(&db(), &team);
    (0..5).map(|cell: i64| roles.get(&cell.to_string()).cloned().unwrap_or_default()).collect()
}

#[test]
fn an_ally_who_would_be_deduced_into_the_chosen_lane_is_deduced_into_another() {
    let seats = |mine| [(Some("Annie"), None), (Some("LeeSin"), None), (None, mine), (Some("Jinx"), None), (Some("Thresh"), None)];
    assert_eq!(lanes(seats(None))[0], "MIDDLE");
    let chosen = lanes(seats(Some("MIDDLE")));
    assert_eq!(chosen[2], "MIDDLE");
    assert_eq!(chosen.iter().collect::<std::collections::HashSet<_>>().len(), 5);
}

#[test]
fn the_lanes_the_client_assigned_stand() {
    let seats = [(Some("Annie"), Some("TOP")), (Some("LeeSin"), Some("JUNGLE")), (None, Some("MIDDLE")), (Some("Jinx"), Some("BOTTOM")), (Some("Thresh"), Some("SUPPORT"))];
    assert_eq!(lanes(seats), ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"]);
}
