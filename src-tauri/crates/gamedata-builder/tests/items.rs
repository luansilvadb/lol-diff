//! Item records: the order of the list, the categories and what the game's files give each item.

mod common;

use gamedata::OrderedMap;
use gamedata_builder::assemble::{item_category, items, Shop};
use gamedata_builder::js::stringify;
use gamedata_builder::model::DdItem;
use gamedata_builder::{Error, Result};
use serde_json::{json, Value};

use common::*;

// `count` shop items from id 1001 on.
fn shop_of(count: u32) -> OrderedMap<DdItem> {
    (1001..1001 + count).map(|id| (id.to_string(), parsed_item(item()))).collect()
}

fn read(all: &OrderedMap<DdItem>, files: &[(u32, Value, &str)]) -> (Result<Shop>, Vec<String>) {
    let mut warnings = Vec::new();
    let shop = items(all, &game_items(files), &mut warnings);
    (shop, warnings)
}

#[test]
fn items_of_one_price_stay_in_the_numeric_order_of_their_ids() {
    // Listed out of order on purpose.
    let all = ["3000", "200", "1001"].map(|id| (id.to_string(), parsed_item(item()))).into_iter().collect();
    let files = [200, 1001, 3000].map(|id| (id, json!({}), ""));
    let ids: Vec<u32> = read(&all, &files).0.unwrap().items.iter().map(|item| item.id).collect();
    assert_eq!(ids, [200, 1001, 3000]);
}

#[test]
fn an_empty_build_list_still_counts_and_boots_are_told_by_their_parts() {
    let pair = json!({ "name": "Greaves", "tags": ["Boots"], "from": ["1001"], "gold": { "total": 1100 } });
    let upgrade = json!({ "name": "Gunmetal", "tags": [], "from": ["3006"], "gold": { "total": 1600 } });
    let empty_into = json!({ "name": "Cap", "into": [], "gold": { "total": 3000 } });
    let all = [("1001", item()), ("3006", pair), ("3170", upgrade), ("9999", empty_into)];
    let all = all.map(|(id, value)| (id.to_string(), parsed_item(value))).into_iter().collect::<OrderedMap<_>>();
    let categories: Vec<_> = all.values().map(|item| item_category(item, &all)).collect();
    assert_eq!(categories, ["component", "boots-upgrade", "boots-upgrade", "component"]);
}

#[test]
fn an_item_keeps_riots_stats_and_gets_the_games_effects_in_each_language() {
    let riot = json!({ "name": "Test Blade", "tags": [], "maps": { "11": true },
        "gold": { "base": 3000, "total": 3000, "sell": 2100, "purchasable": true },
        "description": "<mainText><stats><attention>40</attention> Attack Damage</stats><br><passive>Carve</passive><br>reduces the target's Armor.</mainText>" });
    let all = [("3071".to_string(), parsed_item(riot))].into_iter().collect();
    let carve = "<passive>Carve</passive><br>Reduces the target's Armor by @A@% for 6 seconds. (stacks @B@ times).";
    let (shop, warnings) = read(&all, &[(3071, data(&[("A", 6.0), ("B", 5.0)]), carve)]);
    let shop = shop.unwrap();
    assert_eq!(shop.items[0].features.stats["ad"], 40.0);
    assert_eq!(stringify(&shop.items[0].features.values).unwrap(), r#"{"armorShred":30}"#);
    assert_eq!(shop.effects["en"][&3071][0].name, "Carve");
    assert_eq!(shop.effects["pt-BR"][&3071][0].text, "Reduces the target's Armor by 6% for 6 seconds. (stacks 5 times).");
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn an_item_the_files_lack_keeps_data_dragons_text_and_many_of_them_are_a_source_that_is_down() {
    let all = shop_of(20);
    let files: Vec<_> = (1002..1021).map(|id| (id, json!({}), "")).collect();
    let (shop, warnings) = read(&all, &files);
    let shop = shop.unwrap();
    assert!(shop.effects.is_empty() && shop.items[0].features.values.is_none());
    assert_eq!(warnings, ["item 1001 (Boots): the game's files have no record or no text of it"]);
    let error = read(&all, &files[1..]).0.err().unwrap();
    assert!(matches!(&error, Error::Source { .. }), "{error}");
    assert!(error.to_string().contains("2 of 20 items have no record or text yet, such as 1001 (Boots)"), "{error}");
}

#[test]
fn an_unknown_formula_is_a_warning_and_many_of_them_an_error() {
    let unknown = json!({ "mItemCalculations": { "X": { "__type": "NewCalculation" } } });
    let all = shop_of(20);
    let with = |bad: u32| -> Vec<(u32, Value, &str)> {
        (1001..1021).map(|id| (id, unknown.clone(), if id <= 1000 + bad { "Deals @X@." } else { "" })).collect()
    };
    let (shop, warnings) = read(&all, &with(1));
    assert!(shop.unwrap().effects.is_empty());
    assert!(warnings.iter().any(|w| w == "item 1001 (Boots): pt-BR effects incomplete: unknown formula type NewCalculation"), "{warnings:?}");
    let error = read(&all, &with(2)).0.err().unwrap();
    assert!(matches!(&error, Error::Shape { .. }), "{error}");
    assert!(error.to_string().contains("2 of 20 items use unknown formulas"), "{error}");
}
