//! What one effect or one form does never stands for what another one lacks.

use gamedata::kit::Slot;
use gamedata_kits::Said;
use gamedata_publisher::proof::{compare, prove, Code, Compared, Kind};
use serde_json::{json, Value};

use crate::proof_world::{hit, piece, World};

fn effects(world: &mut World, named: &[(&str, &str)], pieces: &[(&str, &str)]) {
    let item = world.english.items.get_mut(&9001).unwrap();
    let said = named.iter().map(|(name, text)| json!({ "name": name, "text": text })).collect::<Vec<_>>();
    item.effects = Some(serde_json::from_value(Value::Array(said)).unwrap());
    let pieces = pieces.iter().map(|(name, kind)| piece(name, json!({ "Hit": hit(kind) })));
    world.gear["items"][0]["pieces"] = pieces.collect();
}

// Where a heal is missed, going by the words of the item.
fn unhealed(world: &World) -> Vec<String> {
    let found = prove(&world.base(), Kind::Item, "9001");
    let healing = found.into_iter().filter(|f| f.code == Code::Missing && f.what.starts_with("healing"));
    healing.map(|f| f.at).collect()
}

#[test]
fn the_heal_of_one_effect_does_not_cover_another() {
    let mut world = World::new();
    let named = [("Slay", "Attacks heal you."), ("Feast", "Takedowns heal you.")];
    effects(&mut world, &named, &[("Slay", "Heal"), ("Feast", "Magic")]);
    assert_eq!(unhealed(&world), ["Feast"]);
}

#[test]
fn an_effect_with_no_piece_of_its_name_is_held_against_what_no_effect_claims() {
    let mut world = World::new();
    let named = [("Slay", "Attacks heal you."), ("Toll", "Takedowns heal you.")];
    effects(&mut world, &named, &[("Slay", "Heal"), ("Surge", "Magic")]);
    assert_eq!(unhealed(&world), ["Toll"]);
    effects(&mut world, &named, &[("Slay", "Heal"), ("Surge", "Heal")]);
    assert_eq!(unhealed(&world), Vec::<String>::new());
}

#[test]
fn the_heal_of_one_form_does_not_cover_another() {
    let mut world = World::new();
    let mut other = world.kits["probe"]["abilities"][1].clone();
    other["form"] = json!("Beast");
    other["hits"] = json!([hit("Magic")]);
    world.kits["probe"]["abilities"].as_array_mut().unwrap().push(other);
    let said = |form: Option<&str>, words: &str| Said { slot: Slot::Q, form: form.map(str::to_string), words: words.into() };
    let words = vec![said(None, "Heals Probe."), said(Some("Beast"), "Heals Probe.")];
    world.words.insert("probe".to_string(), words);
    let found = prove(&world.base(), Kind::Champion, "Probe");
    let healing: Vec<_> = found.iter().filter(|f| f.code == Code::Missing && f.what.starts_with("healing")).collect();
    assert_eq!(healing.len(), 1, "{found:?}");
    assert!(healing[0].at == "Q" && healing[0].what.contains("Beast"), "{found:?}");
}

#[test]
fn what_an_effect_sets_aside_as_utility_answers_its_own_words() {
    let mut world = World::new();
    let named = [("Haunt", "Gain 20 Move Speed while out of combat."), ("Sabotage", "Attacks on a turret deal 300 true damage.")];
    effects(&mut world, &named, &[("Slay", "Magic")]);
    let missing = |world: &World| {
        let found = prove(&world.base(), Kind::Item, "9001").into_iter().filter(|f| f.code == Code::Missing);
        found.map(|f| f.at).collect::<Vec<_>>()
    };
    assert_eq!(missing(&world), ["Haunt", "Sabotage"]);
    let aside = |kind: &str, name: &str| json!({ "kind": kind, "name": name });
    world.gear["items"][0]["utility"] = json!([aside("OutOfCombatSpeed", "Haunt"), aside("Structures", "Sabotage")]);
    assert_eq!(missing(&world), Vec::<String>::new());
}

#[test]
fn utility_does_not_answer_damage_that_reaches_a_champion() {
    let named = [
        ("Burn", "After taking or dealing damage, deal 15 magic damage per second to nearby enemies."),
        ("Chain", "Attacks deal 60 magic damage to 4 targets, increased to 90 magic damage against Minions."),
        ("Help", "Attacks deal 5 bonus physical damage to minions."),
        ("Sabotage", "While ready, your next Attack against an Epic Monster or Turret deals 300 true damage."),
    ];
    let mut world = World::new();
    effects(&mut world, &named, &[]);
    let kinds = [("Waveclear", "Burn"), ("Jungle", "Chain"), ("Waveclear", "Help"), ("Structures", "Sabotage")];
    world.gear["items"][0]["utility"] = kinds.iter().map(|(kind, name)| json!({ "kind": kind, "name": name })).collect();
    let found = prove(&world.base(), Kind::Item, "9001").into_iter();
    let damage = found.filter(|f| f.code == Code::Missing && f.what.contains("damage:"));
    assert_eq!(damage.map(|f| f.at).collect::<Vec<_>>(), ["Burn", "Chain"]);
}

#[test]
fn a_comma_does_not_part_damage_from_whom_it_reaches() {
    let named = [
        ("Reach", "Attacks on champions, large monsters, and minions deal 20 bonus magic damage."),
        ("Rider", "Attacks deal 20 bonus magic damage, increased against minions."),
        ("Stride", "While out of combat, gain 20 melee / 10 ranged Move Speed."),
        ("Help", "Against minions, Attacks deal 5 bonus physical damage."),
    ];
    let mut world = World::new();
    effects(&mut world, &named, &[]);
    let kinds = [("Waveclear", "Reach"), ("Waveclear", "Rider"), ("OutOfCombatSpeed", "Stride"), ("Waveclear", "Help")];
    world.gear["items"][0]["utility"] = kinds.iter().map(|(kind, name)| json!({ "kind": kind, "name": name })).collect();
    let found = prove(&world.base(), Kind::Item, "9001").into_iter().filter(|f| f.code == Code::Missing);
    assert_eq!(found.map(|f| f.at).collect::<Vec<_>>(), ["Reach", "Rider"]);
}

// A place forgives what it governs, never the next clause, which reaches someone else.
#[test]
fn a_place_named_in_one_clause_does_not_answer_the_next() {
    let named = [
        ("Harvest", "Killing a minion grants a stack, and at 10 stacks your next Attack deals 40 bonus magic damage."),
        ("Ambush", "After being out of combat for 5 seconds, your next Attack deals 40 bonus magic damage."),
        ("Prowl", "While out of combat, gain 20 Move Speed, and your next Attack deals 40 bonus magic damage."),
        ("Bounty", "After killing a minion, your next Attack deals 40 bonus magic damage."),
    ];
    let mut world = World::new();
    effects(&mut world, &named, &[]);
    let waves = named.iter().map(|(name, _)| ("Waveclear", *name));
    let kinds = waves.chain([("OutOfCombatSpeed", "Ambush"), ("OutOfCombatSpeed", "Prowl")]);
    world.gear["items"][0]["utility"] = kinds.map(|(kind, name)| json!({ "kind": kind, "name": name })).collect();
    let found = prove(&world.base(), Kind::Item, "9001").into_iter().filter(|f| f.code == Code::Missing);
    let mut told: Vec<String> = found.map(|f| format!("{} {}", f.at, f.what)).collect();
    told.sort();
    let magic = |name: &str| format!("{name} magic damage: not in the sheet");
    assert_eq!(told, ["Ambush", "Bounty", "Harvest", "Prowl"].map(magic));
}

// Q has a second form, Beast, that heals and hits; the default one only hits.
fn healing_beast(words: &[(Option<&str>, &str)]) -> Vec<String> {
    let mut world = World::new();
    let mut other = world.kits["probe"]["abilities"][1].clone();
    other["form"] = json!("Beast");
    world.q("probe")["hits"] = json!([hit("Magic")]);
    world.kits["probe"]["abilities"].as_array_mut().unwrap().push(other);
    let said = |(form, words): &(Option<&str>, &str)| {
        Said { slot: Slot::Q, form: form.map(str::to_string), words: words.to_string() }
    };
    world.words.insert("probe".to_string(), words.iter().map(said).collect());
    let found = prove(&world.base(), Kind::Champion, "Probe").into_iter();
    found.filter(|f| f.code == Code::Missing && f.what.starts_with("healing")).map(|f| f.what).collect()
}

#[test]
fn the_default_text_also_speaks_for_a_form_that_has_no_words_of_its_own() {
    assert_eq!(healing_beast(&[(None, "Beast: heals Probe.")]), Vec::<String>::new());
    // With words of its own the form answers for them, and the default form for the default text.
    let apart = healing_beast(&[(None, "Heals Probe."), (Some("Beast"), "Heals Probe.")]);
    assert_eq!(apart.len(), 1, "{apart:?}");
    assert!(!apart[0].contains("Beast"), "{apart:?}");
}

// A heal only one form lacks, as the published sheet remembered it before forms were told apart.
#[test]
fn a_gap_remembered_without_its_form_is_no_news() {
    let world = |proof: Value| {
        let mut world = World::new();
        let mut other = world.kits["probe"]["abilities"][1].clone();
        other["form"] = json!("Beast");
        other["hits"] = json!([hit("Magic")]);
        world.kits["probe"]["abilities"].as_array_mut().unwrap().push(other);
        let words = "Heals Probe.".to_string();
        world.words.insert("probe".to_string(), vec![Said { slot: Slot::Q, form: Some("Beast".to_string()), words }]);
        world.kits["probe"]["proof"] = proof;
        world
    };
    let healing_is_news = |proof: Value| {
        let (new, old) = (world(json!({ "gaps": [] })), world(proof));
        let (candidate, published) = (new.base(), old.base());
        let same = |_: Kind, _: &str| true;
        let compared =
            Compared { candidate: &candidate, published: &published, same: &same, identical: &same, same_reading: false };
        compare(&compared).iter().flat_map(|d| &d.findings).any(|f| f.what.starts_with("healing"))
    };
    let gaps = json!(["missing Q: healing: not in the sheet"]);
    assert!(healing_is_news(json!({ "gaps": [] })));
    assert!(!healing_is_news(json!({ "gaps": gaps })));
    // A memory that tells forms apart speaks for the default one only: another form's lack is news.
    assert!(healing_is_news(json!({ "gaps": gaps, "formed": true })));
}
