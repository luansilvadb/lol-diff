//! The game's strings as effects in each language: templates, names, icons and numbers.

mod common;

use gamedata_builder::text::effect_texts;
use serde_json::json;

use common::*;

#[test]
fn a_template_may_name_others() {
    let strings = table(json!({ "outer": "{{ Middle }}!", "middle": "{{Inner}} damage", "inner": "@Value@" }));
    let effects = effect_texts(&composed("{{ Outer }}", ""), &record(data(&[("Value", 7.0)])), &strings, "en").unwrap();
    assert_eq!(effects[0].text, "7 damage!");
    assert!(effect_texts(&composed("{{ Gone }}", ""), &record(json!({})), &strings, "en").is_err());
}

#[test]
fn a_template_chosen_by_range_shows_both_values() {
    let strings = table(json!({
        "split": "{{ Range_@ChampRange@ }}", "range_1": "%i:meleeActive%@Near@", "range_2": "%i:rangedActive%@Far@" }));
    let item = record(data(&[("Near", 20.0), ("Far", 10.0)]));
    let tooltip = composed("Gain {{ Split }}% Move Speed.", "");
    let effects = effect_texts(&tooltip, &item, &strings, "en").unwrap();
    assert_eq!(effects[0].text, "Gain 20% melee / 10% ranged Move Speed.");
}

#[test]
fn names_on_their_own_line_start_effects_and_names_in_a_sentence_do_not() {
    let passives = "<passive>Glory</passive><br>Takedowns grant <passive>Glory</passive>.<br><br><passive>Grow:</passive> more.";
    let actives = "%i:activeEffect% <active>Active -</active> <active>Stasis</active> (%i:cooldown% 30s)<br>Stop.";
    let effects = effect_texts(&composed(passives, actives), &record(json!({})), &table(json!({})), "en").unwrap();
    let read: Vec<_> = effects.iter().map(|e| (e.name.as_str(), e.active, e.text.as_str())).collect();
    assert_eq!(read, [
        ("Glory", None, "Takedowns grant Glory."),
        ("Grow", None, "More."),
        ("Stasis", Some(true), "(cooldown: 30s) Stop."),
    ]);
}

#[test]
fn numbers_lose_the_noise_of_32_bit_floats_and_take_the_decimal_mark_of_the_language() {
    let item = record(data(&[("A", 0.449_999_988_079_071), ("B", 2.5), ("C", 20.010_000_666), ("D", 13.333_33)]));
    let body = "@A*100@% and @B@s, @C@ then @D@, 1.5 more";
    assert_eq!(read(body, &item, "en"), "45% and 2.5s, 20 then 13.3, 1.5 more");
    assert_eq!(read("@A*100@% e @B@s, 1.5", &item, "pt-BR"), "45% e 2,5s, 1,5");
}

#[test]
fn icons_become_words_and_a_cooldown_of_nothing_goes_away() {
    let mut value = data(&[("Cooldown", 30.0)]);
    value["mItemCalculations"] = json!({});
    let body = "<passive>Feed</passive> (%i:cooldown% @Cooldown@s) per target<br>Heal +%i:scaleCrit% 5.";
    assert_eq!(read(body, &record(value), "en"), "(cooldown: 30s per target) Heal +5.");
    assert_eq!(read(body, &record(data(&[("Cooldown", 30.0)])), "pt-BR"), "(recarga: 30s per target) Heal +5.");
    assert_eq!(read("(%i:cooldown% @Cooldown@s) Go.", &record(data(&[("Cooldown", 0.0)])), "en"), "Go.");
    // A value only a match has, alone in parentheses, and parentheses left empty.
    assert_eq!(read("Heal (<healing>@f2@</healing>) now (<br>).", &record(json!({})), "en"), "Heal now.");
}

#[test]
fn a_marker_nothing_answers_gives_no_text_at_all() {
    let tooltip = composed("<passive>A</passive><br>Deals @Gone@.<br><passive>B</passive><br>Fine.", "");
    let error = effect_texts(&tooltip, &record(json!({})), &table(json!({})), "en").unwrap_err();
    assert_eq!(error.to_string(), "no value named Gone");
}

#[test]
fn a_tooltip_without_its_five_sections_is_not_read() {
    let tooltip = "<mainText><section>x</section></mainText>";
    assert!(effect_texts(tooltip, &record(json!({})), &table(json!({})), "en").is_err());
}

#[test]
fn record_attributes_and_effect_amounts_answer_to_their_names() {
    let item = record(json!({ "mFlatHPRegenMod": 4.0, "flatMPRegenMod": 2.0, "mEffectAmount": [15.0, 0.25] }));
    let body = "@FlatHPRegenMod*5@, @FlatMPRegenMod*5@, @Effect1Amount@ and @Effect2Amount*100@%";
    assert_eq!(read(body, &item, "en"), "20, 10, 15 and 25%");
}
