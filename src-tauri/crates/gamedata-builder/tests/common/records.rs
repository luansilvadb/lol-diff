//! Small item records and string tables in the shape of the game's files.

use gamedata::ItemEffectText;
use gamedata_builder::model::{GameItem, GameItems, ItemFile, StringTable};
use gamedata_builder::text::{effect_texts, Unsolved};
use serde_json::{json, Map, Value};

pub fn record(value: Value) -> GameItem {
    serde_json::from_value(value).unwrap()
}

/// A record with these data values.
pub fn data(values: &[(&str, f64)]) -> Value {
    let values: Vec<Value> = values.iter().map(|(name, value)| json!({ "mName": name, "mValue": value })).collect();
    json!({ "mDataValues": values })
}

pub fn formula(parts: Value) -> Value {
    json!({ "__type": "GameCalculation", "mFormulaParts": parts })
}

pub fn number(n: f64) -> Value {
    json!({ "__type": "NumberCalculationPart", "mNumber": n })
}

pub fn table(entries: Value) -> StringTable {
    serde_json::from_value(json!({ "entries": entries, "version": 5 })).unwrap()
}

/// A shop tooltip with these passive and active sections.
pub fn composed(passives: &str, actives: &str) -> String {
    format!(
        "<titleLeft>Item</titleLeft><mainText><section></section><section>10 Armor</section>\
         <section>{passives}</section><section>{actives}</section><section><flavorText>Flavor.</flavorText></section></mainText><br>"
    )
}

pub fn effects_of(passives: &str, record: &GameItem, lang: &str) -> Result<Vec<ItemEffectText>, Unsolved> {
    effect_texts(&composed(passives, ""), record, &table(json!({})), lang)
}

/// The text of one effect without a name whose markup is `body`.
pub fn read(body: &str, record: &GameItem, lang: &str) -> String {
    let effects = effects_of(body, record, lang).unwrap();
    effects.into_iter().map(|effect| effect.text).collect::<Vec<_>>().join(" | ")
}

/// Shop item `id` with its tooltip key, plus `record`'s fields.
pub fn item_entry(id: u32, record: Value) -> (String, Value) {
    let mut entry = json!({ "__type": "ItemData", "itemID": id,
        "mItemDataClient": { "mShopTooltip": format!("GeneratedTip_Item_{id}_TooltipShop") } });
    for (key, value) in record.as_object().cloned().unwrap_or_default() {
        entry[key] = value;
    }
    (format!("Items/{id}"), entry)
}

pub fn tooltip_key(id: u32) -> String {
    format!("generatedtip_item_{id}_tooltipshop")
}

/// The game's files for these items, each with its record and passive section, in both languages.
pub fn game_items(items: &[(u32, Value, &str)]) -> GameItems {
    let records: Map<String, Value> = items.iter().map(|(id, record, _)| item_entry(*id, record.clone())).collect();
    let strings: Map<String, Value> =
        items.iter().map(|(id, _, passives)| (tooltip_key(*id), json!(composed(passives, "")))).collect();
    let file: ItemFile = serde_json::from_value(Value::Object(records)).unwrap();
    let strings = ["pt-BR", "en"].map(|lang| (lang, table(Value::Object(strings.clone())))).into();
    GameItems { url: "items".into(), file, strings }
}
