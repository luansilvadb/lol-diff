//! Item records: what the shop of the rift lists, the order, the categories and what the game's
//! files give each item.

mod common;

use std::collections::{HashMap, HashSet};

use gamedata_builder::assemble::{item_category, items, Shop};
use gamedata_builder::js::stringify;
use gamedata_builder::model::ClientItem;
use gamedata_builder::Result;
use serde_json::{json, Value};

use common::*;

type All = HashMap<u32, ClientItem>;

// Boots under these ids, each changed by what comes with it.
fn shop_of(all: impl IntoIterator<Item = (u32, Value)>) -> All {
    let one = |(id, changes): (u32, Value)| {
        let mut entry = item(id);
        for (key, value) in changes.as_object().cloned().unwrap_or_default() {
            entry[key] = value;
        }
        (id, parsed_item(entry))
    };
    all.into_iter().map(one).collect()
}

fn read(all: &All, files: &[(u32, Value, &str)]) -> (Result<Shop>, Vec<String>) {
    let mut warnings = Vec::new();
    let rift: HashSet<u32> = all.keys().copied().collect();
    let shop = items(all, &rift, &game_items(files), &mut warnings);
    (shop, warnings)
}

fn ids(shop: Result<Shop>) -> Vec<u32> {
    shop.unwrap().items.iter().map(|item| item.id).collect()
}

#[test]
fn only_what_the_rift_sells_and_the_shop_offers_is_listed() {
    let all = shop_of([
        (1001, json!({})),
        (1002, json!({ "inStore": false })),
        (1003, json!({ "requiredChampion": "Kalista" })),
        (1004, json!({ "requiredAlly": "Ornn" })),
        (1005, json!({})),
        (1006, json!({})),
        (20001, json!({})),
    ]);
    let hidden = json!({ "mItemDataAvailability": { "mHidefromAll": true } });
    let files = [1001, 1002, 1003, 1004, 1006, 20001].map(|id| (id, json!({}), ""));
    let mut files = files.to_vec();
    files.push((1005, hidden, ""));
    let rift: HashSet<u32> = all.keys().copied().filter(|&id| id != 1006).collect();
    assert_eq!(ids(items(&all, &rift, &game_items(&files), &mut Vec::new())), [1001]);
}

#[test]
fn items_of_one_price_stay_in_the_numeric_order_of_their_ids() {
    let all = shop_of([3000, 200, 1001].map(|id| (id, json!({}))));
    let files = [200, 1001, 3000].map(|id| (id, json!({}), ""));
    assert_eq!(ids(read(&all, &files).0), [200, 1001, 3000]);
}

#[test]
fn an_item_sells_for_its_share_of_the_total_and_builds_into_the_cheapest_first() {
    let all = shop_of([
        (1001, json!({ "price": 250, "priceTotal": 1250, "to": [3006, 3005, 3047] })),
        (3005, json!({ "priceTotal": 1100 })),
        (3006, json!({ "priceTotal": 1100 })),
        (3047, json!({ "priceTotal": 900 })),
    ]);
    let mut files = [3005, 3006, 3047].map(|id| (id, json!({}), "")).to_vec();
    files.push((1001, json!({ "sellBackModifier": 0.4 }), ""));
    let shop = read(&all, &files).0.unwrap();
    let boots = shop.items.iter().find(|item| item.id == 1001).unwrap();
    assert_eq!(boots.into, [3047, 3005, 3006]);
    assert_eq!(stringify(&boots.gold).unwrap(), r#"{"base":250,"purchasable":true,"total":1250,"sell":500}"#);
    let other = shop.items.iter().find(|item| item.id == 3047).unwrap();
    // 70% of 900, which the game leaves out.
    assert_eq!(stringify(&other.gold).unwrap(), r#"{"base":300,"purchasable":true,"total":900,"sell":630}"#);
}

#[test]
fn an_empty_build_list_still_counts_and_boots_are_told_by_their_parts() {
    let all = shop_of([
        (1001, json!({})),
        (3006, json!({ "from": [1001], "to": [], "priceTotal": 1100 })),
        (3170, json!({ "categories": [], "from": [3006], "to": [], "priceTotal": 1600 })),
        (9999, json!({ "name": "Cap", "categories": [], "to": [], "priceTotal": 3000 })),
    ]);
    let categories = [1001, 3006, 3170, 9999].map(|id| item_category(&all[&id], &all));
    assert_eq!(categories, ["component", "boots-upgrade", "boots-upgrade", "legendary"]);
}

#[test]
fn an_item_keeps_the_shops_stats_and_gets_the_games_effects_in_each_language() {
    let blade = json!({ "name": "Test Blade", "categories": [], "to": [], "price": 3000, "priceTotal": 3000,
        "description": concat!("<mainText><stats><attention> 40</attention> Attack Damage</stats><br>",
            "<passive>Carve</passive><br>reduces the target's Armor.</mainText>") });
    let carve = "<passive>Carve</passive><br>Reduces the target's Armor by @A@% for 6 seconds. (stacks @B@ times).";
    let (shop, warnings) = read(&shop_of([(3071, blade)]), &[(3071, data(&[("A", 6.0), ("B", 5.0)]), carve)]);
    let shop = shop.unwrap();
    assert_eq!(shop.items[0].features.stats["ad"], 40.0);
    assert_eq!(stringify(&shop.items[0].features.values).unwrap(), r#"{"armorShred":30}"#);
    assert_eq!(shop.effects["en"][&3071][0].name, "Carve");
    assert_eq!(
        shop.effects["pt-BR"][&3071][0].text,
        "Reduces the target's Armor by 6% for 6 seconds. (stacks 5 times)."
    );
    assert!(warnings.is_empty(), "{warnings:?}");
}
