//! No text states a zero the game does not write: what the client's export left out of an item's
//! description comes from the game's tooltip, and what has no value anywhere is not said.

use std::fs;

use gamedata::DbTexts;
use gamedata_builder::database::build_database;
use gamedata_builder::text::{missing_values, refuse_missing};
use serde_json::{json, Map, Value};

use crate::common::*;

const STATS: &str = "<stats><attention> 0%</attention> Critical Strike Chance</stats>";
/// What the game's tooltip says: the last sentence counts something during the match.
const TOLD: &str = "<passive>Fanfare</passive><br>Slowing grants Fanfare for @Duration@s. Allies gain \
                    @Speed*100@% Attack Speed. Counted @f2@ so far.";
const ACTIVE: &str = "<active>Pledge</active> (%i:cooldown% @Cooldown@s)<br>Designate an ally.";
/// As the client writes it in Portuguese, then in English.
const ZEROS: &str = "<passive>Fanfare</passive><br>Slowing grants Fanfare for 0s. Allies gain 0 Attack Speed.";
const BLANKS: &str = "<passive>Fanfare</passive><br>Slowing grants Fanfare for  seconds. Allies gain % Attack Speed.";
const WHOLE: &str = "<passive>Stride</passive><br>Gain 10 Move Speed.";

fn shown(id: u32, passives: &str) -> Value {
    let mut entry = item(id);
    entry["description"] = json!(format!("<mainText>{STATS}<br><br>{passives}</mainText>"));
    entry
}

// Item 3000 lacks values in the client's files and item 2000 does not; a rune states a zero.
fn world() -> FakeSource {
    let mut network = network();
    for (locale, passives) in [("default", BLANKS), ("pt_br", ZEROS)] {
        let items = json!([item(1001), shown(2000, WHOLE), shown(3000, passives)]);
        network.0.insert(client_url("15.9", locale, "items.json"), items.to_string());
        let mut perks = perks();
        perks[0]["shortDesc"] = json!("Grants 0 Armor. Burst.");
        network.0.insert(client_url("15.9", locale, "perks.json"), perks.to_string());
    }
    let values = data(&[("Duration", 8.0), ("Speed", 0.3), ("Cooldown", 60.0)]);
    let records = [(1001, json!({})), (2000, values.clone()), (3000, values)];
    let records: Map<String, Value> = records.map(|(id, record)| item_entry(id, record)).into_iter().collect();
    network.0.insert(records_url("15.9"), Value::Object(records).to_string());
    network.0.insert(rift_url("15.9"), rift(&[1001, 2000, 3000]).to_string());
    for locale in ["en_us", "pt_br"] {
        let entries = json!({ tooltip_key(1001): composed("", ""), tooltip_key(2000): composed(TOLD, ""),
            tooltip_key(3000): composed(TOLD, ACTIVE), "spell_summonerflash_name": "Flash",
            "spell_listtype_cost": "Cost" });
        network.0.insert(strings_url("15.9", locale), json!({ "entries": entries }).to_string());
    }
    network
}

fn built() -> (Vec<(&'static str, DbTexts)>, Vec<String>) {
    let out = folder("descriptions");
    let report = build_database(&world(), &options(&out, false), &|_| {}).unwrap();
    let read = |lang: &str| serde_json::from_slice(&fs::read(out.join(format!("texts/{lang}.json"))).unwrap()).unwrap();
    (["pt-BR", "en"].map(|lang| (lang, read(lang))).into(), report.warnings)
}

#[test]
fn what_the_client_left_out_comes_from_the_game_in_every_language() {
    let (texts, warnings) = built();
    let stats = "<maintext><stats><attention>0%</attention> Critical Strike Chance</stats><br><br>";
    for (lang, texts) in &texts {
        let cooldown = if *lang == "pt-BR" { "recarga" } else { "cooldown" };
        // The stats are the record's own; the sentence that counts during the match is not said.
        let expected = format!(
            "{stats}<passive>Fanfare</passive><br>Slowing grants Fanfare for 8s. Allies gain 30% Attack Speed.<br><br>\
             <active>Pledge</active> ({cooldown}: 60s)<br>Designate an ally.</maintext>"
        );
        assert_eq!(texts.items[&3000].description, expected, "{lang}");
        // A description that lacks nothing is the client's, whatever the tooltip says.
        assert_eq!(texts.items[&2000].description, format!("{stats}{WHOLE}</maintext>"), "{lang}");
        assert_eq!(texts.runes[&8112].description.as_deref(), Some("Burst."), "{lang}");
    }
    let refused = |lang: &str| format!("{lang} rune 8112 (Electrocute): a value the game's files do not give");
    for lang in ["pt-BR", "en"] {
        assert!(warnings.iter().any(|line| line.starts_with(&refused(lang))), "{warnings:?}");
    }
}

#[test]
fn a_zero_or_a_percent_sign_alone_is_a_missing_value() {
    let missing = ["for 0s", "gain 0 Speed", "<attention> 0%</attention>", "by % for", "0.0s", "<healing>0</healing>"];
    for text in missing {
        assert_eq!(missing_values(text), 1, "{text}");
    }
    let stated = ["10 Armor", "0.5s and 1,05s", "100% of it", "8 % more", "level 30", "<font color='#000'>x</font>"];
    for text in stated {
        assert_eq!(missing_values(text), 0, "{text}");
    }
}

#[test]
fn a_sentence_with_no_value_anywhere_is_refused_with_the_effect_it_empties() {
    let description = "<maintext><stats><attention>200</attention> Health</stats><br><br><passive>Guard</passive> (0s)<br>\
                       Gain 0 Armor.<br><br><passive>Grow</passive><br>Lasts 3s. Heals 0 Health. Holds 2.</maintext>";
    let kept = "<maintext><stats><attention>200</attention> Health</stats><br><br><passive>Grow</passive><br>\
                Lasts 3s. Holds 2.</maintext>";
    assert_eq!(refuse_missing(description, "").as_deref(), Some(kept));
    assert_eq!(refuse_missing(kept, ""), None);
    // A zero the game's own text writes has its origin there.
    assert_eq!(refuse_missing("Resets to 0.", "Resets to 0."), None);
}

#[test]
fn an_effect_states_no_value_of_nothing() {
    // The record leaves out what is 0, so both read as nothing.
    let item = record(data(&[("Duration", 0.0), ("Cooldown", 0.0)]));
    let body = "Grants haste for @Duration@s. Heals 5.";
    assert_eq!(read(body, &item, "en"), "Heals 5.");
    assert_eq!(read("(%i:cooldown% @Cooldown@s) per target<br>Go.", &item, "en"), "Go.");
    assert!(effects_of("<passive>A</passive><br>Lasts @Duration@s.", &item, "en").unwrap().is_empty());
}
