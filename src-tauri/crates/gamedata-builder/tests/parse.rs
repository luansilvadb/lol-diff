//! Text analysis of the client's descriptions: champion traits, item stats and flags.

mod common;

use gamedata_builder::js::stringify;
use gamedata_builder::text::{champion_traits, item_features, plain, sanitize_html};
use serde_json::json;

use common::*;

#[test]
fn only_known_description_tags_survive_sanitizing_and_placeholders_are_dropped() {
    assert_eq!(sanitize_html("<stats>5 AD</stats><script>x</script>{{ value }}<br/>"), "<stats>5 AD</stats>x<br>");
}

#[test]
fn plain_text_keeps_line_breaks_and_marks_placeholders() {
    assert_eq!(plain("Deals {{ dmg }} damage<br>to <b>enemies</b> "), "Deals ? damage\nto enemies");
}

#[test]
fn plain_text_is_trimmed_as_javascript_trims() {
    // U+FEFF is white space to JavaScript and not to Rust; U+0085 is the other way around.
    assert_eq!(plain("\u{FEFF}\u{A0}x\u{85}"), "x\u{85}");
}

fn traits_of(descriptions: [&str; 4], ranges: [serde_json::Value; 4], passive: &str) -> gamedata::OrderedMap<f64> {
    let mut value = champion();
    for (index, (description, range)) in descriptions.into_iter().zip(ranges).enumerate() {
        value["spells"][index]["description"] = json!(description);
        value["spells"][index]["dynamicDescription"] = json!("");
        value["spells"][index]["range"] = range;
    }
    value["passive"]["description"] = json!(passive);
    champion_traits(&parsed_champion(value), &source_champion(|_| {}).record.spells, 550.0)
}

#[test]
fn champion_traits_are_counted_from_ability_texts_and_ranges() {
    let texts =
        ["Stuns the target and dashes forward.", "Heals for 50 health.", "Grants a shield.", "Deals true damage."];
    let traits = traits_of(texts, [json!([1100]), json!([600]), json!([25000]), json!([1200])], "Slows enemies.");
    let counted =
        ["hardCC", "dash", "heal", "shield", "trueDamage", "slow", "longRange", "range"].map(|name| traits[name]);
    assert_eq!(counted, [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 550.0]);
}

#[test]
fn a_spell_with_no_range_left_is_not_long_and_word_boundaries_are_ascii() {
    // "éstun": JavaScript sees a word boundary after é, a Unicode-aware \b would not.
    let ranges = [json!([]), json!([25000, 30000]), json!([999]), json!([1000, 30000])];
    let traits = traits_of(["éstun", "stuné", "a ſhield", "a \u{212A}nock up"], ranges, "");
    assert_eq!([traits["longRange"], traits["hardCC"], traits["shield"]], [1.0, 2.0, 0.0]);
    let order = stringify(&traits).unwrap();
    assert!(
        order.starts_with(r#"{"hardCC":2,"slow":0,"dash":0,"#) && order.ends_with(r#""longRange":1,"range":550}"#),
        "{order}"
    );
}

fn features(description: &str, categories: &[&str]) -> gamedata::ItemFeatures {
    let mut entry = item(1);
    entry["description"] = json!(description);
    entry["categories"] = json!(categories);
    item_features(&parsed_item(entry))
}

#[test]
fn item_stats_and_flags_are_read_from_the_description() {
    let text = "<mainText><stats>40 Attack Damage<br>20% Armor Penetration<br>5% Move Speed</stats><passive>Carve</passive> applies Grievous Wounds.</mainText>";
    let found = features(text, &["OnHit"]);
    assert_eq!(stringify(&found.stats).unwrap(), r#"{"ad":40,"armorPen":20,"msPct":5}"#);
    assert_eq!(
        (found.flags["grievous"], found.flags["onHit"], found.passives),
        (true, true, vec!["Carve".to_string()])
    );
}

#[test]
fn a_stat_that_is_no_number_is_written_as_null_and_a_passive_closes_with_its_own_tag() {
    let found =
        features("<stats>1.2.3 Armor<BR />\u{A0}5\u{A0}Health</stats><passive>A</active><active> B </active>", &[]);
    assert_eq!(stringify(&found.stats).unwrap(), r#"{"armor":null,"hp":5}"#);
    assert_eq!(found.passives, ["B"]);
}

#[test]
fn item_effects_are_told_apart_by_what_the_text_says_they_do() {
    let flags = |description: &str| {
        let mut names: Vec<String> = features(description, &[]).flags.keys().cloned().collect();
        names.sort();
        names
    };
    assert_eq!(flags("<passive>Mist's Edge</passive><br>Attacks deal <physicalDamage>a percentage</physicalDamage> of enemy's current Health as <physicalDamage>bonus physical damage</physicalDamage> <OnHit>On-Hit</OnHit>."), ["maxHpDamage", "onHitDamage"]);
    // Death's Dance cleanses its own stored damage: no crowd control removal.
    assert_eq!(flags("<passive>Defy</passive><br>cleanse <passive>Ignore Pain's</passive> remaining damage and restore <healing>Health</healing> over 2 seconds."), ["healSelf"]);
    // A text about the owner's own critical strikes is no protection from them.
    assert!(flags("<passive>Flurry</passive><br>Attacks reduce this cooldown by 1 second, increased to 2 seconds for Critical Strikes.")
        .is_empty());
    assert_eq!(flags("<passive>Resilience</passive><br>Receive 30% less damage from Critical Strikes."), ["antiCrit"]);
    // Reducing enemy shields is not a shield of one's own.
    assert_eq!(
        flags("<passive>Shield Reaver</passive><br>Damaging an enemy champion reduces Shields they gain."),
        ["antiShield"]
    );
    assert_eq!(
        flags("<passive>Lifeline</passive><br>grants a <shield>decaying Shield</shield>."),
        ["lifeline", "shieldSelf"]
    );
    assert_eq!(
        flags("<passive>Magical Opus</passive><br>Increases your total <scaleAP>Ability Power by 30%</scaleAP>."),
        ["apMultiplier"]
    );
    assert_eq!(flags("<passive>Torment</passive><br>Damaging Abilities burn enemies for <magicDamage>2% max Health magic damage</magicDamage> per second."), ["burn", "maxHpDamage"]);
}
