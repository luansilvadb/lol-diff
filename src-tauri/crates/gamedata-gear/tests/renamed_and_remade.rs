//! What the reading does by itself when a patch changes an effect nobody has looked at yet.

mod common;

use common::{changed, changed_sources, piece};
use gamedata::gear::{Gear, ItemSheet, RuneSheet};
use gamedata_gear::{read_gear, read_json, Sources};
use gamedata_kits::Strings;
use serde_json::Value;

fn swapped(json: &Value, words: &[(&str, &str)]) -> Value {
    let text = words.iter().fold(json.to_string(), |text, (from, to)| {
        assert!(text.contains(from), "no {from}");
        text.replace(from, to)
    });
    serde_json::from_str(&text).expect("still a record")
}

/// A patch with words changed in its texts and, where `records` says so, in its records too.
fn patched(patch: &str, words: &[(&str, &str)], records: bool) -> Gear {
    let mut sources: Sources = changed_sources(patch);
    let path = format!("{}/tests/changed/{patch}/raw/strings.en_us.json", env!("CARGO_MANIFEST_DIR"));
    let strings = read_json(path.as_ref()).expect("strings");
    sources.strings = Strings::from_table(&swapped(&strings, words));
    if records {
        let both = Value::Array(vec![sources.items.take(), sources.perks.take()]);
        let mut both = swapped(&both, words);
        (sources.items, sources.perks) = (both[0].take(), both[1].take());
    }
    read_gear(&sources, patch).0
}

fn item(gear: &Gear, id: u32) -> &ItemSheet {
    gear.items.iter().find(|item| item.id == id).expect("item recorded")
}

fn rune(gear: &Gear, id: u32) -> &RuneSheet {
    gear.runes.iter().find(|rune| rune.id == id).expect("rune recorded")
}

#[test]
fn sentences_the_game_repeats_are_read_under_any_heading() {
    let known = changed("17.1");
    let headings = [(3008, "Slay"), (3150, "The Spring Court"), (4633, "Infinity"), (3091, "Pact of Mania")];
    let known_as = headings.map(|(_, name)| format!("<passive>{name}</passive><br>"));
    let words = known_as.each_ref().map(|heading| (heading.as_str(), "<passive>Unheard Of</passive><br>"));
    let unheard = patched("17.1", &words, false);
    for (id, name) in headings {
        let (then, now) = (item(&known, id), item(&unheard, id));
        let named = |json: String| json.replace("Unheard Of", name);
        let sheet = |sheet: &ItemSheet| serde_json::to_string(&(&sheet.pieces, &sheet.growth)).expect("a sheet");
        assert_eq!(named(sheet(now)), sheet(then), "{name}");
        assert!(now.unresolved.is_empty(), "{:?}", now.unresolved);
        assert!(now.review.iter().any(|why| why.contains("a new effect")), "{name}: {:?}", now.review);
    }
}

#[test]
fn an_effect_whose_numbers_lost_their_names_is_read_from_its_sentence() {
    let words = [("EternityDamageIncrease", "SomethingElse")];
    let (then, now) = (changed("16.24"), patched("16.24", &words, true));
    let ramp = |gear: &Gear| piece(&item(gear, 4633).pieces, "Void Corruption").effects.clone();
    assert_eq!(ramp(&now), ramp(&then));
    let review = &item(&now, 4633).review;
    assert!(review.iter().any(|why| why.contains("its recipe no longer fits")), "{review:?}");
}

#[test]
fn a_share_is_never_taken_for_one_with_another_name() {
    // In 17.1 that is just what happened, and the new one is in percent points: a hundred times too much.
    let gear = patched("16.24", &[("RegenPercentMax", "RegenPercent")], true);
    let wind = rune(&gear, 8444);
    assert!(wind.pieces.is_empty(), "{:?}", wind.pieces);
    assert!(wind.unresolved.iter().any(|left| left.why.contains("RegenPercentMax")), "{:?}", wind.unresolved);
}
