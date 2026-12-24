//! Everything the draft shows about both teams.

use engine::{team_notes, Db};
use engine::team::TeamNotes;
use serde_json::{json, Value};

use crate::common::{db, parse};
use crate::invented::*;

fn notes(db: &Db, query: Value) -> TeamNotes {
    team_notes(db, &parse(query)).expect("team notes")
}

#[test]
fn the_player_champion_counts_toward_the_ally_team_composition() {
    let db = db_of(&[&tank(), &diver(), &plain()]);
    let allies = json!([{ "championId": "Jarvan" }, { "championId": "Plain" }]);
    let found = notes(&db, json!({ "me": { "championId": "Ornn" }, "allies": allies }));
    assert_eq!(found.composition.allies.map(|c| c.style).as_deref(), Some("ENGAGE"));
}

#[test]
fn empty_slots_unknown_and_repeated_champions_do_not_count_toward_a_composition() {
    let db = db_of(&[&tank(), &diver()]);
    let allies = json!([{ "championId": "Jarvan" }, { "championId": null }, { "championId": "Nobody" },
        { "championId": "Ornn" }]);
    let found = notes(&db, json!({ "me": { "championId": "Ornn" }, "allies": allies }));
    assert_eq!(found.composition.allies, None);
}

#[test]
fn team_notes_for_a_player_alone_hold_the_brief_and_no_composition() {
    let found = notes(&db(), json!({ "me": { "championId": "Ahri", "role": "MIDDLE" }, "allies": [], "enemies": [] }));
    assert_eq!(found.briefs.keys().collect::<Vec<_>>(), ["Ahri"]);
    assert!(found.composition.enemies.is_none() && found.ally_tips.is_empty());
}

#[test]
fn team_notes_hold_a_brief_for_every_known_champion_in_the_game() {
    let db = db_of(&[&marksman(), &enchanter(), &catcher()]);
    let found = notes(&db, json!({
        "me": { "championId": "Ash", "role": "BOTTOM" },
        "allies": [{ "championId": "Lulu" }, { "championId": null }],
        "enemies": [{ "championId": "Thresh" }, { "championId": "Nobody" }],
    }));
    let mut briefed: Vec<&str> = found.briefs.keys().collect();
    briefed.sort_unstable();
    assert_eq!(briefed, ["Ash", "Lulu", "Thresh"]);
}

#[test]
fn team_notes_hold_the_enemy_team_composition() {
    let db = db_of(&[&artillery(), &long_range(), &plain()]);
    let enemies = json!([{ "championId": "Xerath" }, { "championId": "Ezreal" }, { "championId": "Plain" }]);
    let found = notes(&db, json!({ "enemies": enemies }));
    assert_eq!(found.composition.enemies.map(|c| c.style).as_deref(), Some("POKE"));
}
