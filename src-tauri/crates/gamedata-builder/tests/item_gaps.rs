//! Gaps in the game's files about items: a record that is not there, a formula nobody knows and a
//! field that is gone from all of them.

mod common;

use std::collections::{HashMap, HashSet};

use gamedata_builder::assemble::{items, Shop};
use gamedata_builder::model::ClientItem;
use gamedata_builder::{Error, Result};
use serde_json::{json, Value};

use common::*;

type All = HashMap<u32, ClientItem>;

// Twenty items of one price, as the shop lists them.
fn shop_of_twenty() -> All {
    (1001..1021).map(|id| (id, parsed_item(item(id)))).collect()
}

fn read(all: &All, files: &[(u32, Value, &str)]) -> (Result<Shop>, Vec<String>) {
    let mut warnings = Vec::new();
    let rift: HashSet<u32> = all.keys().copied().collect();
    let shop = items(all, &rift, &game_items(files), &mut warnings);
    (shop, warnings)
}

#[test]
fn a_large_shop_in_which_no_record_names_its_share_is_a_field_that_is_gone() {
    let all = shop_of_twenty();
    let files: Vec<_> = (1001..1021).map(|id| (id, json!({}), "")).collect();
    let error = read(&all, &files).0.err().unwrap();
    assert!(matches!(&error, Error::Shape { .. }) && error.to_string().contains("sellBackModifier"), "{error}");
}

// Twenty items, of which the first names its share: the field is there.
fn twenty(record: &Value, bad: u32) -> Vec<(u32, Value, &'static str)> {
    let mut files: Vec<(u32, Value, &str)> =
        (1001..1021).map(|id| (id, record.clone(), if id <= 1000 + bad { "Deals @X@." } else { "" })).collect();
    files[19].1["sellBackModifier"] = json!(0.7);
    files
}

#[test]
fn an_item_the_files_lack_keeps_the_shops_text_and_many_of_them_are_a_source_that_is_down() {
    let all = shop_of_twenty();
    let files = twenty(&json!({}), 0);
    let (shop, warnings) = read(&all, &files[1..]);
    let shop = shop.unwrap();
    assert!(shop.effects.is_empty() && shop.items[0].features.values.is_none());
    assert_eq!(warnings, ["item 1001 (Boots): the game's files have no record or no text of it"]);
    let error = read(&all, &files[2..]).0.err().unwrap();
    assert!(matches!(&error, Error::Source { .. }), "{error}");
    assert!(error.to_string().contains("2 of 20 items have no record or text yet, such as 1001 (Boots)"), "{error}");
}

#[test]
fn an_unknown_formula_is_a_warning_and_many_of_them_an_error() {
    let unknown = json!({ "mItemCalculations": { "X": { "__type": "NewCalculation" } } });
    let all = shop_of_twenty();
    let (shop, warnings) = read(&all, &twenty(&unknown, 1));
    assert!(shop.unwrap().effects.is_empty());
    assert!(
        warnings
            .iter()
            .any(|w| w == "item 1001 (Boots): pt-BR effects incomplete: unknown formula type NewCalculation"),
        "{warnings:?}"
    );
    let error = read(&all, &twenty(&unknown, 2)).0.err().unwrap();
    assert!(matches!(&error, Error::Shape { .. }), "{error}");
    assert!(error.to_string().contains("2 of 20 items use unknown formulas"), "{error}");
}
