//! What the published sheet counted and the new one does not, hit by hit and area by area.

use gamedata_publisher::proof::{compare, Code, Compared, Kind};
use serde_json::{json, Value};

use crate::proof_elsewhere::probe;
use crate::proof_world::{hit, World};

fn lost(published: &World, candidate: &World) -> Vec<String> {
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
