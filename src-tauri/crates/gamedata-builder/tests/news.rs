//! What the kept lists do not know: a new item and a new champion enter by themselves, and are told.

use gamedata::{Champion, Item, RuneData, LEAST_SHARE};
use gamedata_builder::assemble::Records;
use gamedata_builder::lanes::{made, Kept, Made};
use serde_json::{json, Value};

fn item(id: u32, name: &str, stats: Value) -> Item {
    let price = if name == "Ring" { 400 } else { 3000 };
    serde_json::from_value(json!({ "id": id, "nameEn": name, "gold": { "total": price }, "tags": [], "from": [], "into": [],
        "category": "legendary", "features": { "stats": stats, "flags": {}, "passives": [] }, "icon": "" }))
    .unwrap()
}

fn champion(id: &str, class: &str, damage: &str) -> Champion {
    serde_json::from_value(json!({ "id": id, "key": 1, "tags": [class], "info": {}, "stats": {}, "positions": ["MIDDLE"],
        "positionRates": null, "attackType": "RANGED", "damageType": damage, "ratings": {}, "passiveIcon": "", "spells": [],
        "traits": {}, "icon": "" }))
    .unwrap()
}

fn lane(first: Value) -> Value {
    json!({ "runes": [], "shards": [], "spells": [], "skills": "QWE", "start": "Ring", "boots": {}, "bootsAfter": 1, "first": first,
        "later": {} })
}

/// A mage and a fighter somebody counted, when the shop had the staff, the tome and the axe.
fn world(items: &[Item], champions: &[Champion]) -> Made {
    let kept: Kept = serde_json::from_value(json!({ "items": ["Ring", "Staff", "Tome", "Axe"], "champions": {
        "Mage": { "damage": "AP", "lanes": { "MIDDLE": lane(json!({ "Staff": 60, "Tome": 20 })) } },
        "Fighter": { "damage": "AD", "lanes": { "MIDDLE": lane(json!({ "Axe": 70 })) } } } }))
    .unwrap();
    made(&kept, &Records { champions, items, runes: &RuneData::default(), summoners: &[] })
}

fn shop() -> Vec<Item> {
    let ring = item(1, "Ring", json!({ "ap": 20 }));
    vec![ring, item(2, "Staff", json!({ "ap": 90 })), item(3, "Tome", json!({ "ap": 60, "haste": 20 })), item(4, "Axe", json!({ "ad": 60 }))]
}

fn known() -> Vec<Champion> {
    vec![champion("Mage", "Mage", "AP"), champion("Fighter", "Fighter", "AD")]
}

#[test]
fn a_new_item_enters_the_lists_of_those_most_like_it_with_the_least_share() {
    let mut items = shop();
    items.push(item(9, "Crown", json!({ "ap": 100 })));
    let made = world(&items, &known());
    assert_eq!(made.lanes["Mage"]["MIDDLE"].first, [(2, 60.0), (3, 20.0), (9, LEAST_SHARE)]);
    assert_eq!(made.lanes["Fighter"]["MIDDLE"].first, [(4, 70.0)]);
    assert!(made.news.iter().any(|line| line.starts_with("new item Crown, like Staff and Tome: entered the lists of Mage MIDDLE")), "{:?}", made.news);
}

#[test]
fn a_new_champion_starts_from_the_lists_of_those_most_like_it() {
    let mut champions = known();
    champions.push(champion("Witch", "Mage", "AP"));
    let made = world(&shop(), &champions);
    let first = &made.lanes["Witch"]["MIDDLE"].first;
    assert_eq!((first[0].0, made.lanes["Witch"]["MIDDLE"].skills.len()), (4, 18), "the mean of both: there are only two");
    assert!(made.news.contains(&"new champion Witch MIDDLE: starts from the lists of Mage, Fighter".to_string()), "{:?}", made.news);
}

#[test]
fn what_the_game_took_away_leaves_the_lists_and_is_told() {
    let items: Vec<Item> = shop().into_iter().filter(|item| item.name_en != "Staff").collect();
    let made = world(&items, &known());
    assert_eq!(made.lanes["Mage"]["MIDDLE"].first, [(3, 20.0)]);
    assert!(made.news.contains(&"gone from the game: Staff".to_string()), "{:?}", made.news);
}
