//! A promise the sheet keeps in another shape, and one the game took out of the words.

use gamedata_publisher::proof::{compare, prove, Code, Compared, Kind};
use serde_json::{json, Value};

use crate::proof_world::{piece, World};

// One item whose only effect carries `effects`, as the words `text` tell of it.
fn told(text: &str, effects: Value) -> World {
    let mut world = World::new();
    let said = json!([{ "name": "Slay", "text": text }]);
    world.english.items.get_mut(&9001).unwrap().effects = Some(serde_json::from_value(said).unwrap());
    let pieces = effects.as_array().unwrap().iter().map(|effect| piece("Slay", effect.clone()));
    world.gear["items"][0]["pieces"] = pieces.collect();
    world
}

fn missed(world: &World) -> Vec<String> {
    let found = prove(&world.base(), Kind::Item, "9001").into_iter().filter(|f| f.code == Code::Missing);
    found.map(|f| f.what).collect()
}

#[test]
fn cutting_shields_answers_more_damage_to_them_and_no_other() {
    let cut = json!([{ "ShieldBreak": { "amount": { "t": [{ "c": [0.33] }] }, "seconds": 1.5 } }]);
    let shields = told("Deal 50% increased damage to shields.", cut.clone());
    assert_eq!(missed(&shields), Vec::<String>::new());
    let more = told("Deal 50% increased damage to shields. Deal increased damage to champions.", cut);
    assert_eq!(missed(&more), ["more damage: not in the sheet"]);
}

#[test]
fn raising_damage_answers_a_share_of_it_dealt_as_true_damage_and_no_other() {
    let raise = json!([{ "Amplify": { "amount": { "t": [{ "c": [0.21] }] }, "of": "All" } }]);
    let share = told("Each second, deal an additional +0.7% damage as true damage.", raise.clone());
    assert_eq!(missed(&share), Vec::<String>::new());
    let flat = told("Attacks deal 30 bonus true damage.", raise);
    assert_eq!(missed(&flat), ["true damage: not in the sheet"]);
}

fn boost(stat: &str) -> Value {
    json!({ "Boost": { "stat": stat, "amount": { "t": [{ "c": [10.0] }] } } })
}

// What a sheet that gave armor loses with an attack speed one in its place, under the words `text`.
fn lost(old: &World, text: &str) -> Vec<String> {
    let new = told(text, json!([boost("AttackSpeed")]));
    let (published, candidate) = (old.base(), new.base());
    let same = |_: Kind, _: &str| false;
    let (published, candidate) = (&published, &candidate);
    let compared = Compared { candidate, published, same: &same, identical: &same, same_reading: false };
    let found = compare(&compared).into_iter().flat_map(|decision| decision.findings);
    found.filter(|f| f.code == Code::Lost).map(|f| f.what).collect()
}

#[test]
fn what_the_words_take_back_is_not_lost() {
    // The second sentence speaks of penetration, which takes no resistance back from the first.
    let before = "Light Attacks grant 8 Armor for 5s. \u{25d8} Dark Attacks grant 10% Armor Penetration.";
    let old = told(before, json!([boost("Armor")]));
    assert_eq!(lost(&old, "Attacks grant 10% Armor Penetration."), Vec::<String>::new());
    let held = lost(&old, before);
    assert!(held.len() == 1 && held[0].ends_with("boost Armor"), "{held:?}");
}
