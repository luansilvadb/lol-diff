//! How far keys reach and take the champion where the records leave it to the script.

use std::path::PathBuf;

use gamedata::kit::{Kit, Mechanic, Slot, Target};
use gamedata_kits::{read_champion, Strings};
use serde_json::Value as Json;

use super::common::{ability, close, kit, plain};

fn record(path: &str) -> Json {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reach").join(path);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Sheets built from the recordings in `fixtures/reach`.
pub fn recorded(champion: &str) -> Kit {
    let strings = Strings::from_table(&record("lol.stringtable.json"));
    let file = record(&format!("characters/{champion}.bin.json"));
    read_champion(champion, &file, &strings).unwrap_or_else(|e| panic!("{e}"))
}

fn dash(champion: &str, slot: Slot) -> Option<f64> {
    ability(&recorded(champion), slot).dash.and_then(|dash| dash.distance)
}

#[test]
fn every_dash_says_how_far() {
    assert_eq!(dash("aurelionsol", Slot::W), Some(1500.0));
    assert_eq!(dash("ekko", Slot::R), Some(850.0));
    assert_eq!(dash("sett", Slot::R), Some(400.0));
}

#[test]
fn a_lunge_whose_record_names_no_range_goes_as_far_as_the_game_casts_it() {
    assert_eq!(dash("fiora", Slot::Q), Some(400.0));
}

#[test]
fn a_held_dash_grows_no_farther_than_its_record_says() {
    let ksante = recorded("ksante");
    let w = ability(&ksante, Slot::W);
    assert_eq!(w.dash.and_then(|dash| dash.distance), Some(450.0));
    assert_eq!(w.charge.and_then(|charge| charge.reach), Some(450.0));
}

#[test]
fn a_key_that_dashes_and_then_throws_reaches_as_the_throw_does_and_takes_him_that_far() {
    assert_eq!(ability(&recorded("sylas"), Slot::E).range, Some(850.0));
    assert_eq!(dash("sylas", Slot::E), Some(850.0));
}

#[test]
fn what_is_cast_over_the_whole_map_is_missing_no_range() {
    let gangplank = recorded("gangplank");
    assert_eq!(ability(&gangplank, Slot::R).range, None);
    assert!(!gangplank.review.iter().any(|line| line.starts_with("R: range")), "{:#?}", gangplank.review);
}

#[test]
fn a_spirit_reaches_as_far_as_it_steps_out() {
    assert_eq!(ability(&recorded("yone"), Slot::E).range, Some(300.0));
}

#[test]
fn a_whole_volley_stores_eight_bolts_to_execute_with() {
    let mel = recorded("mel");
    let threshold = mel.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::ExecuteUnder { health, .. } => Some(health.value(1, 1, &plain)),
        _ => None,
    });
    close(threshold.unwrap_or_default(), 100.0);
}

#[test]
fn what_is_aimed_at_a_place_with_a_radius_of_effect_bursts_around_it() {
    let swain = kit("swain");
    let w = ability(&swain, Slot::W);
    assert_eq!((w.target, w.width), (Target::Area, Some(325.0)));
}

#[test]
fn a_dash_that_goes_farther_only_to_an_ally_takes_him_as_far_as_his_own() {
    // "If dashing to an ally, the distance of the dash is significantly increased".
    let ksante = recorded("ksante");
    let e = ability(&ksante, Slot::E);
    assert_eq!(e.dash.and_then(|dash| dash.distance), Some(250.0));
    assert_eq!(e.range, Some(250.0));
}
