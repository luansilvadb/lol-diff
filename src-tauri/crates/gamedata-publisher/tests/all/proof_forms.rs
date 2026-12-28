//! The default text of a key also tells of forms the game gives no words of their own: only the
//! stretch that tells of one is held against its pieces.

use gamedata::kit::Slot;
use gamedata_kits::Said;
use gamedata_publisher::proof::{prove, Code, Kind};
use serde_json::{json, Value};

use crate::proof_world::{hit, World};

const ELISE: &str = "<keywordMajor>Human Form</keywordMajor>: Probe bites, dealing magic damage.";
const KAYN: &str = "Probe dashes, dealing physical damage.<br><br><keywordMajor>Shadow Assassin:</keywordMajor> \
                    The dash reaches farther.<br><br><keywordMajor>Darkin Slayer:</keywordMajor> Heals Probe.";

// What Q lacks of its default text `words`, each with whether it is sure, when the default form hits
// with `own` and the other `forms`, all without words of their own, with theirs.
fn lacking(words: &str, own: &[&str], forms: &[(&str, &[&str])]) -> Vec<(bool, String)> {
    lacking_with(json!([]), words, own, forms)
}

fn lacking_with(mechanics: Value, words: &str, own: &[&str], forms: &[(&str, &[&str])]) -> Vec<(bool, String)> {
    let mut world = World::new();
    world.kits["probe"]["mechanics"] = mechanics;
    // The short text speaks of the key as a whole, which is not what is tried here.
    world.english.champions.get_mut("Probe").unwrap().spells[0].description = "Probe moves.".to_string();
    let hits = |kinds: &[&str]| kinds.iter().map(|kind| hit(kind)).collect::<Value>();
    let q = world.q("probe");
    q["controls"] = json!([]);
    q["hits"] = hits(own);
    let q = q.clone();
    for (form, kinds) in forms {
        let mut other = q.clone();
        other["form"] = json!(form);
        other["hits"] = hits(kinds);
        world.kits["probe"]["abilities"].as_array_mut().unwrap().push(other);
    }
    world.words.insert("probe".to_string(), vec![Said { slot: Slot::Q, form: None, words: words.to_string() }]);
    let found = prove(&world.base(), Kind::Champion, "Probe").into_iter();
    let missing = found.filter(|f| f.code == Code::Missing && f.at == "Q");
    missing.map(|f| (f.sure, f.what.split(" (\"").next().unwrap_or_default().to_string())).collect()
}

fn told(sure: bool, what: &str) -> Vec<(bool, String)> {
    vec![(sure, what.to_string())]
}

#[test]
fn another_form_does_not_answer_for_what_the_default_one_lost() {
    let spider: &[(&str, &[&str])] = &[("SpiderQ", &["Magic"])];
    assert_eq!(lacking(ELISE, &["Magic"], spider), []);
    assert_eq!(lacking(ELISE, &[], spider), told(true, "magic damage: not in the sheet"));
}

#[test]
fn each_stretch_of_the_default_text_is_held_against_the_form_it_tells_of() {
    let both: &[(&str, &[&str])] = &[("Rhaast", &["Physical", "Heal"]), ("ShadowAssassin", &["Physical"])];
    // The heal told of the form no label names is the one of the only form left.
    assert_eq!(lacking(KAYN, &["Physical"], both), []);
    assert_eq!(lacking(KAYN, &[], both), told(true, "physical damage: not in the sheet"));
    let healless: &[(&str, &[&str])] = &[("Rhaast", &["Physical"]), ("ShadowAssassin", &["Physical", "Heal"])];
    let lost = "healing: not in the sheet of the Rhaast form";
    assert_eq!(lacking(KAYN, &["Physical"], healless), told(true, lost));
    // The text parts the two: what the default form keeps does not stand for what another one lost.
    assert_eq!(lacking(KAYN, &["Physical", "Heal"], healless), told(true, lost));
}

#[test]
fn a_text_that_does_not_tell_the_forms_apart_leaves_a_doubt() {
    let words = "Deals magic damage and heals Probe.";
    let healing: &[(&str, &[&str])] = &[("SpiderQ", &["Magic", "Heal"])];
    assert_eq!(lacking(words, &["Magic"], healing), told(false, "healing: not in the sheet"));
    assert_eq!(lacking(words, &["Magic"], &[("SpiderQ", &["Magic"])]), told(true, "healing: not in the sheet"));
}

#[test]
fn a_tag_that_only_begins_like_a_break_does_not_part_the_sentence() {
    let words = "Probe restores <lifeSteal>20 Health</lifeSteal>.";
    assert_eq!(lacking(words, &["Magic"], &[("SpiderQ", &["Magic"])]), told(true, "healing: not in the sheet"));
}

const SMALL_PRINT: &str = "Probe bites, dealing magic damage.<br><rules><br>Heals Probe.</rules>";

#[test]
fn small_print_stays_out_of_a_cut_text() {
    assert_eq!(lacking(SMALL_PRINT, &["Magic"], &[("SpiderQ", &["Magic"])]), []);
}

#[test]
fn the_text_of_a_key_with_one_form_is_read_whole() {
    assert_eq!(lacking(SMALL_PRINT, &["Magic"], &[]), []);
}

#[test]
fn a_label_that_is_no_name_of_a_form_heads_none() {
    let healing: &[(&str, &[&str])] = &[("SpiderQ", &["Magic", "Heal"])];
    let marked = ["Max Stacks:", "Upgraded:", "Persistent Aura:", "Burn:"];
    let marked = marked.map(|label| format!("<keywordMajor>{label}</keywordMajor>"));
    for label in ["<recast>Recast:</recast>", "Max Stacks:"].into_iter().chain(marked.iter().map(String::as_str)) {
        let words = format!("{ELISE}<br><br>{label} Heals Probe.");
        assert_eq!(lacking(&words, &["Magic"], healing), told(true, "healing: not in the sheet"), "{label}");
    }
}

// The next basic ability does the conditional part of its default entry: only what is written in
// that part may stand for the other form.
#[test]
fn what_empower_plays_from_the_default_entry_is_no_certain_loss() {
    let words = "Probe bites, dealing magic damage.<br><br><keywordMajor>Max Ferocity:</keywordMajor> Heals Probe.";
    let lost = "healing: not in the sheet of the EEmp form";
    let empowered = |own: &[(&str, &str)], empower: bool| {
        let piece = json!({ "Empower": { "counted": [{ "Cast": "Q" }], "every": 4 } });
        let mut world = World::new();
        world.kits["probe"]["mechanics"] = empower.then_some(piece).into_iter().collect();
        world.english.champions.get_mut("Probe").unwrap().spells[0].description = "Probe moves.".to_string();
        let hits = own.iter().map(|(kind, when)| {
            let mut one = hit(kind);
            one["when"] = json!(when);
            one
        });
        let q = world.q("probe");
        q["controls"] = json!([]);
        q["hits"] = hits.collect();
        let mut other = q.clone();
        other["form"] = json!("EEmp");
        other["hits"] = json!([]);
        world.kits["probe"]["abilities"].as_array_mut().unwrap().push(other);
        world.words.insert("probe".to_string(), vec![Said { slot: Slot::Q, form: None, words: words.to_string() }]);
        let found = prove(&world.base(), Kind::Champion, "Probe").into_iter();
        let healing = found.filter(|f| f.code == Code::Missing && f.what.starts_with("healing"));
        healing.map(|f| (f.sure, f.what.split(" (\"").next().unwrap_or_default().to_string())).collect::<Vec<_>>()
    };
    let (plain, conditional) = (("Magic", "Always"), ("Heal", "IfCondition"));
    assert_eq!(empowered(&[plain, ("Heal", "Always"), conditional], false), told(true, lost));
    assert_eq!(empowered(&[plain, conditional], true), told(false, lost));
    // The part that stood for the other form is gone: nothing excuses it.
    assert_eq!(empowered(&[plain, ("Heal", "Always")], true), told(true, lost));
    // The plain part is gone and the conditional one is still there.
    assert_eq!(empowered(&[conditional], true), told(false, lost));
}
