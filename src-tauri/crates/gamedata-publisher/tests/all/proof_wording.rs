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

// What a sheet loses with an ability haste boost in the place of all it gave, under the words `text`.
fn lost(old: &World, text: &str) -> Vec<String> {
    let new = told(text, json!([boost("AbilityHaste")]));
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

#[test]
fn more_damage_to_someone_else_in_the_same_sentence_is_not_answered_by_cutting_shields() {
    let cut = json!([{ "ShieldBreak": { "amount": { "t": [{ "c": [0.33] }] }, "seconds": 1.5 } }]);
    for text in [
        "Deal 50% increased damage to shields and increased damage to champions below 40% Health.",
        "Deal increased damage to champions below 40% Health, as well as increased damage to shields.",
        "Deal 50% increased damage to shields and champions below 40% Health.",
    ] {
        assert_eq!(missed(&told(text, cut.clone())), ["more damage: not in the sheet"], "{text}");
    }
}

// A share of the damage turned into true damage is no rise of it.
#[test]
fn only_an_additional_share_of_true_damage_is_answered_by_raising_damage() {
    let raise = json!([{ "Amplify": { "amount": { "t": [{ "c": [0.21] }] }, "of": "All" } }]);
    for text in [
        "Attacks deal 20% of the damage as true damage.",
        "Deal 10% of damage as true damage to enemies below 30% Health.",
        "Deal 10% of your bonus damage as true damage.",
    ] {
        assert_eq!(missed(&told(text, raise.clone())), ["true damage: not in the sheet"], "{text}");
    }
    let extra = told("Deal 10% bonus damage as true damage.", raise);
    assert_eq!(missed(&extra), Vec::<String>::new());
}

// The words give it in a way no rule of a promise reads, or beside words that take another thing.
#[test]
fn a_stat_the_words_still_give_is_lost_however_they_give_it() {
    let both = json!([boost("Armor"), boost("MagicResist")]);
    let old = told("Attacks grant 8 Armor and Magic Resist.", both);
    for text in [
        "Attacks grant 8 Armor and Magic Resist, and 10% Armor Penetration and Magic Penetration.",
        "Light Attacks increase your Armor and Magic Resist by 8.",
        "Light Attacks give +8 Armor and +8 Magic Resist.",
        "Attacks grant you 8 bonus resistances (Armor and Magic Resist) for 5s, reduced to 4 for ranged champions.",
    ] {
        let held = lost(&old, text).join("; ");
        assert!(held.contains("boost Armor") && held.contains("boost MagicResist"), "{text}: {held}");
    }
    let armor = lost(&old, "Attacks increase your Armor by 8.").join("; ");
    assert!(armor.contains("boost Armor") && !armor.contains("boost MagicResist"), "{armor}");
    let speed = told("Gain 20 Move Speed.", json!([boost("MoveSpeed")]));
    let held = lost(&speed, "Takedowns give +20 Move Speed, reduced to 10 for ranged champions.").join("; ");
    assert!(held.contains("boost MoveSpeed"), "{held}");
    let ranged = "Attacks grant 6 to 8 (by level) <scaleArmor>Armor and Magic Resist</scaleArmor>.";
    assert!(lost(&old, ranged).join("; ").contains("boost Armor"));
    let split = lost(&speed, "Attacking grants 20 melee / 10 ranged Move Speed.").join("; ");
    assert!(split.contains("boost MoveSpeed"), "{split}");
    for text in ["Attacks reduce their Armor and Magic Resist by 10%.", "Deals damage equal to 5% of your bonus Armor."] {
        assert_eq!(lost(&old, text), Vec::<String>::new(), "{text}");
    }
}

// The stat is named, and nothing says it is what is gained: it may be what something is worked out
// from, and nobody is accused of losing it.
#[test]
fn a_stat_the_words_only_reckon_with_is_not_surely_lost() {
    for (before, stat, text) in [
        ("Gain 30 Armor.", "Armor", "Attacks deal bonus physical damage equal to your Armor."),
        ("Gain 30 Armor.", "Armor", "Attacks deal bonus damage based on the target's Armor."),
        ("Gain 30 Armor.", "Armor", "Damage is increased against enemies with more Armor than you."),
        ("Gain 30% Attack Speed.", "AttackSpeed", "Attacks deal 20 bonus damage, increased by your bonus Attack Speed."),
        ("Gain 20 Move Speed.", "MoveSpeed", "Deal 10% increased damage to enemies whose Movement Speed is lower than yours."),
    ] {
        let old = told(before, json!([boost(stat)]));
        assert_eq!(lost(&old, text), Vec::<String>::new(), "{text}");
        let held = lost(&old, before).join("; ");
        assert!(held.contains(&format!("boost {stat}")), "{before}: {held}");
    }
}
