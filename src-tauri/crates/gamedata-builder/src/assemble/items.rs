//! The shop items of Summoner's Rift, with their effects and numbers from the game's files.

use std::collections::{BTreeMap, HashMap};

use gamedata::{GoldValue, Item, ItemEffectText, OrderedMap};

use super::category::{gold_total, item_category};
use super::item_effects::{self, Effects};
use super::item_tally::Tally;
use crate::model::{DdItem, GameItem, GameItems};
use crate::{js, text, Error, Result};

const SR_MAP: &str = "11";

/// Per app language, the effects of each item that has them.
pub type ShopEffects = BTreeMap<&'static str, BTreeMap<u32, Vec<ItemEffectText>>>;

pub struct Shop {
    pub items: Vec<Item>,
    pub effects: ShopEffects,
}

fn is_shop_item(id: &str, item: &DdItem) -> bool {
    let named = |who: &Option<String>| who.as_ref().is_some_and(|who| !who.is_empty());
    js::parse_number(id) < 10000.0
        && item.maps.as_ref().and_then(|maps| maps.get(SR_MAP)) == Some(&true)
        && item.gold.get("purchasable") == Some(&GoldValue::Flag(true))
        && !named(&item.required_champion)
        && !named(&item.required_ally)
        && item.hide_from_all != Some(true)
}

fn id_of(text: &str) -> Result<u32> {
    text.parse().map_err(|_| Error::Data(format!("item id \"{text}\" is not a number")))
}

fn ids_of(list: &Option<Vec<String>>) -> Result<Vec<u32>> {
    list.iter().flatten().map(|id| id_of(id)).collect()
}

struct Reader<'a> {
    all: &'a OrderedMap<DdItem>,
    records: HashMap<String, GameItem>,
    game: &'a GameItems,
    tally: Tally,
}

impl Reader<'_> {
    fn item(&mut self, id: &str, en: &DdItem) -> Result<(Item, Effects)> {
        let mut features = text::item_features(en);
        let label = format!("{id} ({})", en.name);
        let effects = item_effects::read(&label, &mut features, id, &self.records, self.game, &mut self.tally);
        let item = Item {
            id: id_of(id)?,
            name_en: en.name.clone(),
            gold: en.gold.clone(),
            tags: en.tags.clone().unwrap_or_default(),
            from: ids_of(&en.from)?,
            into: ids_of(&en.into)?,
            category: item_category(en, self.all).to_string(),
            features,
            icon: format!("img/item/{id}.png"),
        };
        Ok((item, effects))
    }
}

/// Cheapest first; items of one price stay in the order of their ids.
pub fn items(en: &OrderedMap<DdItem>, game: &GameItems, warnings: &mut Vec<String>) -> Result<Shop> {
    let shop: Vec<_> = js::entries(en).into_iter().filter(|(id, item)| is_shop_item(id, item)).collect();
    let ids: Vec<&String> = shop.iter().map(|(id, _)| *id).collect();
    let records = game.file.records(&game.url, &ids, warnings)?;
    let mut reader = Reader { all: en, records, game, tally: Tally::default() };
    let mut items = Vec::with_capacity(shop.len());
    let mut effects = ShopEffects::new();
    for (id, found) in shop {
        let (item, per_lang) = reader.item(id, found)?;
        for (lang, texts) in per_lang.into_iter().filter(|(_, texts)| !texts.is_empty()) {
            effects.entry(lang).or_default().insert(item.id, texts);
        }
        items.push(item);
    }
    warnings.extend(reader.tally.finish(&game.url, items.len())?);
    items.sort_by(|a, b| gold_total(&a.gold).total_cmp(&gold_total(&b.gold)));
    Ok(Shop { items, effects })
}
