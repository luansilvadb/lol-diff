//! What one part of a sheet lacks and another part of the same champion answers for.

use gamedata::kit::Slot;
use gamedata_kits::Said;
use gamedata_publisher::proof::{prove, Code, Finding, Kind};
use serde_json::{json, Value};

use crate::proof_world::{hit, World};

fn of_q(world: &World) -> Vec<Finding> {
    let found = prove(&world.base(), Kind::Champion, "Probe").into_iter();
    found.filter(|finding| finding.at == "Q").collect()
}

fn sure(findings: &[Finding]) -> Vec<&str> {
    findings.iter().filter(|finding| finding.sure).map(|finding| finding.what.as_str()).collect()
}

// A probe whose Q only hits with `kinds`, and whose short text of it is `words`.
pub fn probe(words: &str, kinds: &[&str]) -> World {
    let mut world = World::new();
    world.english.champions.get_mut("Probe").unwrap().spells[0].description = words.to_string();
    let q = world.q("probe");
    q["controls"] = json!([]);
    q["hits"] = kinds.iter().map(|kind| hit(kind)).collect();
    world
}

fn add_form(world: &mut World, form: &str, change: impl Fn(&mut Value)) {
    let mut other = world.q("probe").clone();
    other["form"] = json!(form);
    change(&mut other);
    world.kits["probe"]["abilities"].as_array_mut().unwrap().push(other);
}

fn tell(world: &mut World, words: &str) {
    let said = Said { slot: Slot::Q, form: None, words: words.to_string() };
    world.words.insert("probe".to_string(), vec![said]);
}

#[test]
fn a_share_dealt_on_top_is_kept_by_a_raise_of_the_damage() {
    let mut world = probe("Probe deals an additional 20% damage dealt as magic damage.", &["Physical"]);
    assert!(!sure(&of_q(&world)).is_empty());
    let amount = json!({ "t": [{ "c": [0.2] }] });
    world.q("probe")["boosts"] = json!([{ "stat": "Damage", "amount": amount, "conditional": false }]);
    assert_eq!(sure(&of_q(&world)), [""; 0]);
}

#[test]
fn a_shorter_wait_of_its_own_keeps_what_a_form_says_of_the_cooldown() {
    let words = "Probe dashes, dealing magic damage.<br><br><keywordMajor>Shadow Assassin:</keywordMajor> \
                 Reduces the cooldown to @Wait@ seconds.<br><br><keywordMajor>Darkin Slayer:</keywordMajor> \
                 Heals Probe.";
    let lacking = |wait: f64| {
        let mut world = probe("Probe moves.", &["Magic"]);
        add_form(&mut world, "Rhaast", |form| form["hits"] = json!([hit("Magic"), hit("Heal")]));
        add_form(&mut world, "ShadowAssassin", |form| form["cooldown"] = json!([wait]));
        tell(&mut world, words);
        of_q(&world).iter().any(|finding| finding.sure && finding.what.contains("cooldown given back"))
    };
    assert!(lacking(8.0));
    assert!(!lacking(5.0));
}

#[test]
fn a_cooldown_given_back_to_a_named_ability_is_looked_for_on_its_key() {
    let mut world = probe("Reduces the cooldown of Passive by 3 seconds.", &["Magic"]);
    assert!(!sure(&of_q(&world)).is_empty());
    let refund = json!({ "what": "Itself", "seconds": { "t": [{ "c": [3.0] }] }, "share": null });
    world.kits["probe"]["abilities"][0]["refunds"] = json!([{ "on": "Attack", "refund": refund }]);
    assert_eq!(sure(&of_q(&world)), [""; 0]);
}

#[test]
fn what_another_form_counts_answers_for_nothing_in_this_one() {
    let words = "Probe places a trap, dealing magic damage.<br><br><keywordMajor>Darkin Slayer:</keywordMajor> \
                 Heals Probe.";
    let mut world = probe("Probe moves.", &["Magic"]);
    add_form(&mut world, "Rhaast", |form| form["hits"] = json!([hit("Magic"), hit("Heal")]));
    world.q("probe")["hits"][0]["when"] = json!("IfCondition");
    tell(&mut world, words);
    let trap = of_q(&world).into_iter().find(|f| f.code == Code::Uncounted).map(|f| f.sure);
    assert_eq!(trap, Some(true));
}

#[test]
fn a_wait_given_back_on_a_takedown_keeps_no_other_one() {
    let kill = "Killing a unit reduces this Ability's Cooldown to 3 seconds.";
    let hunt = "Pouncing at a Hunted enemy reduces this Ability's Cooldown to 3 seconds.";
    let lacking = |words: &str| {
        let mut world = probe("Probe moves.", &["Magic"]);
        let refund = json!({ "what": "Itself", "seconds": { "t": [{ "c": [3.0] }] }, "share": null });
        world.q("probe")["refunds"] = json!([{ "on": "Takedown", "refund": refund }]);
        tell(&mut world, words);
        sure(&of_q(&world)).iter().any(|what| what.contains("cooldown given back"))
    };
    assert!(!lacking(kill));
    assert!(lacking(&format!("{kill}<br><br>{hunt}")));
}

#[test]
fn a_control_left_to_a_condition_here_is_not_answered_by_another_form() {
    let mut world = World::new();
    add_form(&mut world, "Rhaast", |_| ());
    world.q("probe")["controls"][0]["conditional"] = Value::Bool(true);
    let left = of_q(&world).into_iter().find(|f| f.code == Code::LeftOut).map(|f| f.sure);
    assert_eq!(left, Some(true));
}

#[test]
fn a_control_left_to_a_condition_here_and_handed_to_others_is_a_doubt() {
    let mut world = World::new();
    world.q("probe")["controls"][0]["conditional"] = Value::Bool(true);
    assert!(!sure(&of_q(&world)).is_empty());
    let stun = json!({ "kind": "Stun", "duration": { "t": [{ "c": [1.0] }] }, "conditional": false });
    let spreads = |on: &str| json!([{ "Spreads": { "on": [{ "Hit": on }], "every": 1, "over": "Area", "controls": [stun.clone()] } }]);
    world.kits["probe"]["mechanics"] = spreads("R");
    assert!(!sure(&of_q(&world)).is_empty(), "another key's piece answers for nothing");
    world.kits["probe"]["mechanics"] = spreads("Q");
    assert_eq!(sure(&of_q(&world)), [""; 0]);
}
