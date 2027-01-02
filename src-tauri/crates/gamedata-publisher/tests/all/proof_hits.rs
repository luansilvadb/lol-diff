//! What the published sheet counted and the new one does not, hit by hit and area by area.

use gamedata_publisher::proof::{compare, prove, Code, Compared, Kind};
use serde_json::{json, Value};

use crate::proof_elsewhere::probe;
use crate::proof_world::{hit, World};

pub fn lost(published: &World, candidate: &World) -> Vec<String> {
    let (published, candidate) = (published.base(), candidate.base());
    let same = |_: Kind, _: &str| true;
    let compared =
        Compared { candidate: &candidate, published: &published, same: &same, identical: &same, same_reading: true };
    let findings = compare(&compared).into_iter().flat_map(|decision| decision.findings);
    findings.filter(|finding| finding.code == Code::Lost).map(|finding| finding.what).collect()
}

fn magic(source: &str) -> Value {
    let mut hit = hit("Magic");
    hit["source"] = json!(source);
    hit
}

#[test]
fn a_second_hit_moved_into_a_piece_is_still_a_second_hit() {
    let mut published = probe("Probe strikes.", &["Magic", "Magic"]);
    published.q("probe")["hits"][1]["source"] = json!("Second");
    let mut candidate = probe("Probe strikes.", &["Magic"]);
    assert!(!lost(&published, &candidate).is_empty());
    let mut second = hit("Magic");
    second["source"] = json!("Second");
    candidate.kits["probe"]["mechanics"] = json!([{ "AtMaxStacks": { "slot": "Q", "hits": [second] } }]);
    assert_eq!(lost(&published, &candidate), [""; 0]);
}

// Q as `abilities` hit, beside a piece that holds one hit of `source`; then the same without its last.
fn cut(abilities: &[Value], name: &str, mut body: Value, source: &str) -> Vec<String> {
    body["hits"] = json!([magic(source)]);
    let mut published = probe("Probe strikes.", &["Magic"]);
    published.q("probe")["hits"] = json!(abilities);
    published.kits["probe"]["mechanics"] = json!([{ name: body }]);
    let mut candidate = probe("Probe strikes.", &["Magic"]);
    candidate.q("probe")["hits"] = json!(&abilities[..abilities.len() - 1]);
    candidate.kits["probe"]["mechanics"] = published.kits["probe"]["mechanics"].clone();
    lost(&published, &candidate)
}

#[test]
fn a_hit_a_piece_holds_hides_no_loss_of_the_key_s_own() {
    let two = [magic("Slash"), magic("Thrust")];
    let mut often = magic("Slash");
    often["count"] = json!(4.0);
    // A third strike and two marks, as Xin Zhao's, Akali's and Viego's passives lay them; then what
    // the key deals later, a hit of its own or a copy; and a hit beside one that lands often.
    let cases = [
        (&two, "EveryNth", json!({ "counted": ["Attack", { "Hit": "Q" }], "every": 3 }), "Passive"),
        (&two, "Mark", json!({ "applied": [{ "Hit": "Q" }, { "Hit": "E" }] }), "Passive"),
        (&two, "Mark", json!({ "applied": [{ "Hit": "Q" }, { "Hit": "W" }] }), "Passive"),
        (&two, "Later", json!({ "slot": "Q" }), "Third"),
        (&two, "Later", json!({ "slot": "Q" }), "Thrust"),
        (&[often, magic("Thrust")], "Later", json!({ "slot": "E" }), "Other"),
    ];
    for (abilities, name, body, source) in cases {
        let found = cut(abilities, name, body, source);
        assert!(found.iter().any(|what| what.contains("several")), "{name} {source}: {found:?}");
    }
}

#[test]
fn a_piece_that_names_no_key_is_the_passive_s_own() {
    let mut published = probe("Probe strikes.", &["Magic"]);
    published.kits["probe"]["abilities"][0]["hits"] = json!([magic("Auto"), magic("Aura")]);
    let mut candidate = probe("Probe strikes.", &["Magic"]);
    candidate.kits["probe"]["abilities"][0]["hits"] = json!([magic("Auto")]);
    assert!(!lost(&published, &candidate).is_empty());
    let aura = json!({ "counted": ["Attack", { "Cast": "Q" }], "max": 3, "hits": [magic("Aura")] });
    candidate.kits["probe"]["mechanics"] = json!([{ "AtMaxStacks": aura }]);
    assert_eq!(lost(&published, &candidate), [""; 0]);
}

#[test]
fn shots_said_to_go_at_the_nearest_never_were_an_area() {
    let gone = |words: &str| {
        let mut published = probe(words, &["Magic"]);
        published.q("probe")["target"] = json!("Line");
        !lost(&published, &probe(words, &["Magic"])).is_empty()
    };
    assert!(gone("Probe fires through all in a line."));
    assert!(!gone("Probe keeps firing at the nearest enemy."));
}

// Q with these hits, and the pieces of the probe's sheet.
fn q_with(hits: &[Value], mechanics: Value) -> World {
    let mut world = probe("Probe strikes.", &["Magic"]);
    world.q("probe")["hits"] = json!(hits);
    world.kits["probe"]["mechanics"] = mechanics;
    world
}

fn when(source: &str, when: &str) -> Value {
    let mut hit = magic(source);
    hit["when"] = json!(when);
    hit
}

#[test]
fn an_ordinary_hit_lost_shows_beside_one_that_takes_a_condition_or_its_best() {
    let mut published = q_with(&[magic("Base"), when("Wall", "IfCondition")], json!([]));
    published.q("probe")["depends"] = json!([{ "what": "Wall", "on": "Wall" }]);
    let mut candidate = q_with(&[when("Wall", "IfCondition")], json!([]));
    candidate.q("probe")["depends"] = published.q("probe")["depends"].clone();
    assert!(!lost(&published, &candidate).is_empty());
    let best = q_with(&[magic("Base"), when("Most", "AtBest")], json!([]));
    assert!(!lost(&best, &q_with(&[when("Most", "AtBest")], json!([]))).is_empty(), "the best one takes its place");
    // Neither is a loss: a best case the fight never counted, and one the ordinary hit now stands for.
    assert_eq!(lost(&best, &q_with(&[magic("Base")], json!([]))), [""; 0]);
    assert_eq!(lost(&q_with(&[when("Most", "AtBest")], json!([])), &best), [""; 0]);
}

#[test]
fn a_hit_lost_shows_where_only_pieces_hold_the_damage_of_a_key() {
    // None of the key's own, two in one piece, whatever it calls its lists; and one beside a piece
    // that is not the key's and still hits with the same kind.
    let lists = |first: &[Value], each: &[Value]| json!([{ "Stored": { "slot": "Q", "first": first, "each": each } }]);
    let two = q_with(&[], lists(&[magic("First")], &[magic("Each")]));
    assert!(!lost(&two, &q_with(&[], lists(&[magic("First")], &[]))).is_empty());
    let aside = json!({ "Spreads": { "on": [{ "Hit": "Q" }], "every": 1, "over": "Area", "hits": [magic("Splash")] } });
    let own = json!({ "Later": { "slot": "Q", "hits": [magic("Blast")] } });
    let published = q_with(&[], json!([own, aside.clone()]));
    let mut emptied = own;
    emptied["Later"]["hits"] = json!([]);
    assert!(!lost(&published, &q_with(&[], json!([emptied.clone(), aside.clone()]))).is_empty());
    // Moved into the key's own ability, it is the same hit of the same key.
    assert_eq!(lost(&published, &q_with(&[magic("Blast")], json!([emptied, aside]))), [""; 0]);
}

#[test]
fn what_pieces_alone_hold_proves_no_second_cast() {
    let second = |own: &[Value], held: &[Value]| {
        let mut world = q_with(own, json!([{ "Later": { "slot": "Q", "hits": held } }]));
        world.english.champions.get_mut("Probe").unwrap().spells[0].description = "Recast to deal damage.".to_string();
        let found = prove(&world.base(), Kind::Champion, "Probe");
        found.iter().any(|finding| finding.at == "Q" && finding.what.starts_with("a second cast"))
    };
    assert!(second(&[], &[magic("One"), magic("Two")]));
    assert!(!second(&[magic("One")], &[magic("Two")]));
}

#[test]
fn a_hit_the_passive_hands_to_the_keys_it_awakens_stays_the_passive_s() {
    let on_cooldown = json!([{ "OnCooldown": { "counted": [{ "Cast": "Q" }], "hits": [magic("Bolt")] } }]);
    let published = q_with(&[magic("Base")], on_cooldown);
    let candidate = q_with(&[magic("Base")], json!([{ "Awakens": { "slot": "Q", "hits": [magic("Bolt")] } }]));
    assert_eq!(lost(&published, &candidate), [""; 0]);
}
