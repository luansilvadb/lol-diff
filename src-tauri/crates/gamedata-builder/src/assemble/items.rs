//! The shop items of Summoner's Rift, with their full effects and numbers from Meraki.

use std::collections::HashMap;

use gamedata::{GoldValue, Item, ItemEffectText, ItemFeatures, OrderedMap};

use super::category::{gold_total, item_category};
use crate::model::{DdItem, MerakiItem};
use crate::{js, text, Error, Result};

const SR_MAP: &str = "11";

fn is_shop_item(id: &str, item: &DdItem) -> bool {
    let named = |who: &Option<String>| who.as_ref().is_some_and(|who| !who.is_empty());
    js::parse_number(id) < 10000.0
        && item.maps.as_ref().and_then(|maps| maps.get(SR_MAP)) == Some(&true)
        && item.gold.get("purchasable") == Some(&GoldValue::Flag(true))
        && !named(&item.required_champion)
        && !named(&item.required_ally)
        && item.hide_from_all != Some(true)
}

// Riot's stats and flags, with the flags settled and the numbers added from the full effects.
fn features(item: &DdItem, meraki: Option<&MerakiItem>) -> (ItemFeatures, Option<Vec<ItemEffectText>>) {
    let mut features = text::item_features(item);
    if meraki.is_none() {
        return (features, None);
    }
    let effects = text::effect_texts(meraki);
    let values = text::effect_values(&effects);
    features.flags = text::refine_flags(&features.flags, &effects, &values);
    features.values = (!values.is_empty()).then_some(values);
    (features, (!effects.is_empty()).then_some(effects))
}

fn id_of(text: &str) -> Result<u32> {
    text.parse().map_err(|_| Error::Data(format!("item id \"{text}\" is not a number")))
}

fn ids_of(list: &Option<Vec<String>>) -> Result<Vec<u32>> {
    list.iter().flatten().map(|id| id_of(id)).collect()
}

fn item(id: &str, en: &DdItem, all: &OrderedMap<DdItem>, meraki: Option<&MerakiItem>) -> Result<Item> {
    let (features, effects) = features(en, meraki);
    Ok(Item {
        id: id_of(id)?,
        name_en: en.name.clone(),
        gold: en.gold.clone(),
        tags: en.tags.clone().unwrap_or_default(),
        from: ids_of(&en.from)?,
        into: ids_of(&en.into)?,
        category: item_category(en, all).to_string(),
        features,
        effects,
        icon: format!("img/item/{id}.png"),
    })
}

/// Cheapest first; items of one price stay in the order of their ids.
pub fn items(en: &OrderedMap<DdItem>, meraki: &HashMap<String, MerakiItem>) -> Result<Vec<Item>> {
    let shop = js::entries(en).into_iter().filter(|(id, item)| is_shop_item(id, item));
    let mut items = shop.map(|(id, found)| item(id, found, en, meraki.get(id))).collect::<Result<Vec<_>>>()?;
    items.sort_by(|a, b| gold_total(&a.gold).total_cmp(&gold_total(&b.gold)));
    Ok(items)
}
