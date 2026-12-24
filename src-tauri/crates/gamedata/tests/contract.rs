//! The contract against its TypeScript counterpart, which the app still reads the files with.

use gamedata::{DbMeta, GoldValue, OrderedMap, DATA_LOCALES, SCHEMA};

const STORE: &str = include_str!("../../../../src/core/data/store.ts");
const LOCALES: &str = include_str!("../../../../src/core/data/locales.ts");

#[test]
fn the_schema_is_the_one_the_app_expects() {
    assert!(STORE.contains(&format!("export const SCHEMA = {SCHEMA};")));
}

#[test]
fn every_language_has_the_locale_of_the_app() {
    let listed = LOCALES.lines().filter(|l| l.trim_start().contains(": '") && l.ends_with("',")).count();
    assert_eq!(listed, DATA_LOCALES.len());
    for (lang, locale) in DATA_LOCALES {
        let lines = [format!("  '{lang}': '{locale}',"), format!("  {lang}: '{locale}',")];
        assert!(lines.iter().any(|line| LOCALES.contains(line.as_str())), "{lang}");
    }
}

#[test]
fn meta_keeps_the_field_names_and_order_of_the_app() {
    let text = r#"{"schema":6,"version":"16.24.1","languages":["en"],"builtAt":"x","champions":1,"items":2,"failures":0}"#;
    let meta: DbMeta = serde_json::from_str(text).unwrap();
    assert_eq!(serde_json::to_string(&meta).unwrap(), text);
}

#[test]
fn a_gold_object_keeps_its_order_and_flag() {
    let text = r#"{"base":300.0,"purchasable":true,"total":300.0,"sell":210.0}"#;
    let gold: OrderedMap<GoldValue> = serde_json::from_str(text).unwrap();
    assert_eq!(gold["purchasable"], GoldValue::Flag(true));
    assert_eq!(serde_json::to_string(&gold).unwrap(), text);
}
